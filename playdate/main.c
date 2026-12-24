// The part of Lumkin that talks to the Playdate. The game itself is Rust: see src/lib.rs.
#include <stdio.h>
#include <string.h>
#include "pd_api.h"

typedef struct { float dt, x, y, crank; uint32_t held, extra; } LkIn;
extern void lk_start(uint32_t seed, const uint8_t *save);
extern void lk_frame(const LkIn *in, uint8_t *frame);
extern int lk_sound(int16_t *out, int n);
extern int lk_save(uint8_t *out, int now);
extern const int lk_save_len;
extern uint32_t lk_spent[13], lk_missed(uint32_t *waiting);

static PlaydateAPI *pd;
static uint32_t extra;
uint32_t lk_now(void) { return (uint32_t)(pd->system->getElapsedTime() * 1e6f); }
static unsigned began;
// The first steps of every start go to a small file, so a hang can be placed afterwards.
static void SAY(const char *what) {
    char *t; int n = pd->system->formatString(&t, "%s after %d ms\n", what, (int)(pd->system->getCurrentTimeMilliseconds() - began));
    pd->system->logToConsole("%s", t);
    SDFile *f = pd->file->open("steps.txt", what[0] == '-' ? kFileWrite : kFileAppend); if (f) { pd->file->write(f, t, n); pd->file->close(f); }
    pd->system->realloc(t, 0);
}
void lk_fail(const uint8_t *file, uint32_t line) {
    static char t[80]; snprintf(t, sizeof t, "stopped at %s line %d", (const char *)file, (int)line); SAY(t);
    pd->system->error("Lumkin %s", t); for (;;) pd->system->delay(100);
}
static uint8_t save[256];

static void keep(void) {
    // Written beside the old one first, so a flat battery can never leave half a pet.
    SDFile *f = pd->file->open("pet.new", kFileWrite);
    if (!f) return;
    int n = pd->file->write(f, save, lk_save_len);
    pd->file->close(f);
    if (n != lk_save_len) return;
    pd->file->unlink("pet.sav", 0);
    pd->file->rename("pet.new", "pet.sav");
}
static void store(int now) { if (lk_save(save, now)) keep(); }
static int fetch(const char *name) {
    SDFile *f = pd->file->open(name, kFileReadData);
    if (!f) return 0;
    // A pet from before there was anything to buy has 64 bytes; the rest stays zero, which the game reads as nothing bought.
    for (int i = 0; i < (int)sizeof save; i++) save[i] = 0;
    int n = pd->file->read(f, save, lk_save_len);
    pd->file->close(f);
    return n == lk_save_len || n == 64;
}
static void on_map(void *u) { extra |= 1; }
static void on_egg(void *u) { extra |= 4; }

#ifdef BENCH
// The speed test makes sound faster than it is played, which would be an awful noise: do the work, but keep quiet.
static int sound(void *ctx, int16_t *l, int16_t *r, int n) { lk_sound(l, n); memset(l, 0, n * sizeof *l); return 1; }
#else
static int sound(void *ctx, int16_t *l, int16_t *r, int n) { return lk_sound(l, n); }
#endif

#ifdef BENCH
extern int lk_bench(uint32_t k); extern uint32_t lk_osc_differs(uint32_t n); extern void lk_bench_frame(uint8_t *frame);
// How long writing a save takes: the sound that is ready must last through it.
static void bench_store(void) {
    float sum = 0, most = 0; for (int i = 0; i < 10; i++) { pd->system->resetElapsedTime(); keep(); float t = pd->system->getElapsedTime(); sum += t; if (t > most) most = t; }
    char w[80]; snprintf(w, sizeof w, "scene saves: %d most %d", (int)(sum * 1e5f), (int)(most * 1e6f)); SAY(w);
    snprintf(w, sizeof w, "scene synth: %d of 500 blocks differ from the plain sum", (int)lk_osc_differs(500)); SAY(w);
}
// Draws every still test scene ten times, and those where the pet runs and the view turns sixty times, and reports where the time went, in microseconds a frame.
static int update(void *u) {
    static const char *const NAME[] = { "sky", "clouds", "land", "scenery", "creatures", "sparkles", "hud", "fade", "update", "render", "dots", "sound", "tris" };
    static int k = -1, n = 10, all = 10; static uint32_t total, most; static char w[256];
    if (n == all) {
        if (k >= 0) { int m = snprintf(w, sizeof w, "scene %d: %d", k, (int)(total / all)); for (int i = 0; i < 13; i++) m += snprintf(w + m, sizeof w - m, " %s %d", NAME[i], (int)(lk_spent[i] / all)); snprintf(w + m, sizeof w - m, " most %d", (int)most); SAY(w); }
        k++; if (k > 0 && k < 99 && !lk_bench(k)) { bench_store(); SAY("all done"); k = 99; } else if (k == 0) lk_bench(0);
        for (int i = 0; i < 13; i++) lk_spent[i] = 0; total = 0; most = 0; n = 0; all = k > 4 ? 60 : 10;
    }
    if (k >= 99) { k = 98; n = 0; return 0; }
    pd->system->resetElapsedTime(); lk_bench_frame(pd->graphics->getFrame()); uint32_t t = lk_now(); total += t; if (t > most) most = t; n++;
    pd->graphics->markUpdatedRows(0, LCD_ROWS - 1); return 1;
}
#else
static int update(void *u) {
    float dt = pd->system->getElapsedTime(); pd->system->resetElapsedTime();
    // A short tap during a slow frame is up again by now, but counts.
    PDButtons held, down; pd->system->getButtonState(&held, &down, NULL);
    LkIn in = { dt, 0, 0, pd->system->isCrankDocked() ? 0 : pd->system->getCrankChange(), held | down, extra | (uint32_t)down << 8 };
    extra = 0;
    static int first; if (first < 3) SAY("frame");
    lk_frame(&in, pd->graphics->getFrame());
    if (first < 3) { first++; SAY("drawn"); }
    pd->graphics->markUpdatedRows(0, LCD_ROWS - 1);
    store(0);
    return 1;
}
#endif
#ifdef _WINDLL
__declspec(dllexport)
#endif
int eventHandler(PlaydateAPI *p, PDSystemEvent event, uint32_t arg) {
    if (event == kEventInit) {
        pd = p; began = pd->system->getCurrentTimeMilliseconds(); char w[48]; snprintf(w, sizeof w, "- begin, stack near %p", (void *)w); SAY(w);
        // An even 30 a second. A picture that takes longer is followed by the next at once.
        pd->display->setRefreshRate(30);
#ifdef BENCH
        int ok = 0;
#else
        int ok = fetch("pet.sav") || fetch("pet.new");
#endif
        lk_start(
#ifdef BENCH
            7,
#else
            pd->system->getSecondsSinceEpoch(NULL),
#endif
             ok ? save : NULL); SAY(ok ? "world made, pet found" : "world made, new egg");
        pd->system->addMenuItem("map & songs", on_map, NULL);
        pd->system->addMenuItem("new egg", on_egg, NULL);
        pd->sound->addSource(sound, NULL, 0);
        pd->system->resetElapsedTime();
#ifdef BENCH
        pd->system->setAutoLockDisabled(1); // or it sleeps before the next test
#endif
        pd->system->setUpdateCallback(update, NULL);
    } else if (pd && (event == kEventTerminate || event == kEventLock || event == kEventPause || event == kEventLowPower)) {
#ifndef BENCH
        store(1);
#endif
    }
    return 0;
}
