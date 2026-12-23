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

static PlaydateAPI *pd;
static uint32_t extra;
void lk_fail(const uint8_t *file, uint32_t line) { pd->system->error("Lumkin stopped at %s line %d", (const char *)file, (int)line); for (;;) pd->system->delay(100); }
static unsigned began;
// The first steps of every start go to a small file, so a hang can be placed afterwards.
static void SAY(const char *what) {
    char *t; int n = pd->system->formatString(&t, "%s after %d ms\n", what, (int)(pd->system->getCurrentTimeMilliseconds() - began));
    pd->system->logToConsole("%s", t);
    SDFile *f = pd->file->open("steps.txt", what[0] == '-' ? kFileWrite : kFileAppend); if (f) { pd->file->write(f, t, n); pd->file->close(f); }
    pd->system->realloc(t, 0);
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
        static int told; if (told < 6) { char w[48]; told++; snprintf(w, sizeof w, "work %d us, most %d us", (int)(sum / 30 * 1e6f), (int)(most * 1e6f)); SAY(w); }
        pd->system->logToConsole("work %d us, most %d us, fps %d", (int)(sum / 30 * 1e6f), (int)(most * 1e6f), (int)(pd->display->getFPS() + 0.5f)); at = 0;
    }
    store(0);
    return 1;
}
#ifdef _WINDLL
__declspec(dllexport)
#endif
int eventHandler(PlaydateAPI *p, PDSystemEvent event, uint32_t arg) {
    if (event == kEventInit) {
        pd = p; began = pd->system->getCurrentTimeMilliseconds(); SAY("- begin");
        pd->display->setRefreshRate(50);
        int ok = fetch("pet.sav") || fetch("pet.new");
        lk_start(pd->system->getSecondsSinceEpoch(NULL), ok ? save : NULL); SAY("world made");
        pd->system->addMenuItem("map & songs", on_map, NULL);
        pd->system->addMenuItem("sound on/off", on_sound, NULL);
        pd->system->addMenuItem("new egg", on_egg, NULL);
        pd->sound->addSource(sound, NULL, 0);
        pd->system->resetElapsedTime();
        pd->system->setUpdateCallback(update, NULL);
    } else if (pd && (event == kEventTerminate || event == kEventLock || event == kEventPause || event == kEventLowPower)) store(1);
    return 0;
}
