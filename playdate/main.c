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
extern uint32_t lk_spent[13];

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

static void store(int now) {
    if (!lk_save(save, now)) return;
    // Written beside the old one first, so a flat battery can never leave half a pet.
    SDFile *f = pd->file->open("pet.new", kFileWrite);
    if (!f) return;
    int n = pd->file->write(f, save, lk_save_len);
    pd->file->close(f);
    if (n != lk_save_len) return;
    pd->file->unlink("pet.sav", 0);
    pd->file->rename("pet.new", "pet.sav");
}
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
static void on_sound(void *u) { extra |= 2; }
static void on_egg(void *u) { extra |= 4; }

static int sound(void *ctx, int16_t *l, int16_t *r, int n) { return lk_sound(l, n); }

#ifdef BENCH
extern int lk_bench(uint32_t k); extern void lk_bench_frame(uint8_t *frame);
// Draws every test scene ten times and reports where the time went, in microseconds a frame.
static int update(void *u) {
    static const char *const NAME[] = { "sky", "clouds", "land", "scenery", "creatures", "sparkles", "hud", "fade", "update", "render", "dots", "sound", "tris" };
    static int k = -1, n = 10; static uint32_t total; static char w[256];
    if (n == 10) {
        if (k >= 0) { int m = snprintf(w, sizeof w, "scene %d: %d", k, (int)(total / 10)); for (int i = 0; i < 13; i++) m += snprintf(w + m, sizeof w - m, " %s %d", NAME[i], (int)(lk_spent[i] / 10)); SAY(w); }
        k++; if (k > 0 && k < 99 && !lk_bench(k)) { SAY("all done"); k = 99; } else if (k == 0) lk_bench(0);
        for (int i = 0; i < 13; i++) lk_spent[i] = 0; total = 0; n = 0;
    }
    if (k >= 99) { k = 98; n = 0; return 0; }
    pd->system->resetElapsedTime(); lk_bench_frame(pd->graphics->getFrame()); total += lk_now(); n++;
    pd->graphics->markUpdatedRows(0, LCD_ROWS - 1); return 1;
}
#else
static int update(void *u) {
    static float times[30]; static int at;
    float dt = pd->system->getElapsedTime(); pd->system->resetElapsedTime();
    PDButtons held; pd->system->getButtonState(&held, NULL, NULL);
    LkIn in = { dt, 0, 0, pd->system->isCrankDocked() ? 0 : pd->system->getCrankChange(), held, extra };
    extra = 0;
    static int first; if (first < 3) SAY("frame");
    lk_frame(&in, pd->graphics->getFrame());
    if (first < 3) { first++; SAY("drawn"); }
    pd->graphics->markUpdatedRows(0, LCD_ROWS - 1);
    times[at] = pd->system->getElapsedTime();
    if (++at == 30) {
        float sum = 0, most = 0; for (int i = 0; i < 30; i++) { sum += times[i]; if (times[i] > most) most = times[i]; }
static const char *const NAME[] = { "sky", "clouds", "land", "scenery", "creatures", "sparkles", "hud", "fade", "update", "render", "dots", "sound", "tris" };
        static char w[256]; int n = snprintf(w, sizeof w, "work %d most %d fps %d:", (int)(sum / 30 * 1e6f), (int)(most * 1e6f), (int)(pd->display->getFPS() + 0.5f));
        for (int i = 0; i < 13; i++) { n += snprintf(w + n, sizeof w - n, " %s %d", NAME[i], (int)(lk_spent[i] / 30)); lk_spent[i] = 0; }
        static int told; if (told < 8) { told++; SAY(w); } else pd->system->logToConsole("%s", w); at = 0;
    }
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
        pd->display->setRefreshRate(50);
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
        pd->system->addMenuItem("sound on/off", on_sound, NULL);
        pd->system->addMenuItem("new egg", on_egg, NULL);
        pd->sound->addSource(sound, NULL, 0);
        pd->system->resetElapsedTime();
        pd->system->setUpdateCallback(update, NULL);
    } else if (pd && (event == kEventTerminate || event == kEventLock || event == kEventPause || event == kEventLowPower)) {
#ifndef BENCH
        store(1);
#endif
    }
    return 0;
}
