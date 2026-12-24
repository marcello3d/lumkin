// Plays the game on this Mac with frames as slow as we like, and asks for sound all the while just as the Playdate's sound thread does: soundtest FRAMES PRESS OUT.
// FRAMES: a time in ms for every frame, or mixed, spikes, once, stall. PRESS 1 plays a note after 40 seconds. Run by tools/pd-sound.sh.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "check.h"
extern uint32_t lk_missed(uint32_t *waiting);
void lk_fail(const uint8_t *m, uint32_t line) { printf("FAILED at %s:%u\n", m, line); exit(1); }
static double now, played, begin, frame; static int in, call; static FILE *out; static long total;
static uint32_t least = 1 << 30, most;
// The speaker takes 256 samples at a time.
static void speak(double t) { now = t; while (played + 256 / 44100. <= now) { int16_t b[256]; uint32_t w; lk_missed(&w); if (now > 10) { if (w < least) least = w; if (w > most) most = w; } lk_sound(b, 256); fwrite(b, 2, 256, out); played += 256 / 44100.; total += 256; } }
// The game looks at the clock between its steps; so this is where time passes. Shares of a frame as measured on the Playdate: update, then sky, clouds, land, scenery, creatures, ...
uint32_t lk_now(void) {
    static const double AT[] = { 0, .02, .02, .02, .035, .05, .17, .39, .86, .861, .88, .881, .885, .99, 1 };
    if (in) { double a = AT[call < 14 ? call : 14]; call++; speak(begin + frame * a); return (uint32_t)(frame * a * 1e6); } return 0; }
static uint8_t pic[52 * 240];
int main(int n, char **a) {
    if (n < 4) return 1; out = fopen(a[3], "wb"); lk_start(7, 0); int press = atoi(a[2]); uint32_t r = 12345; double last = 1 / 30.; const char *how = a[1]; uint32_t early = 0; int calls = 0;
    for (int k = 0; now < 90; k++) {
        r ^= r << 13; r ^= r >> 17; r ^= r << 5; double ms = 33.3; int go = k >= 900; double t = now;
        if (go) { if (!strcmp(how, "mixed")) ms = (double[]){ 33, 100, 300, 500 }[r >> 9 & 3]; else if (!strcmp(how, "spikes")) ms = k % 150 == 0 ? 300 : 33.3; else if (!strcmp(how, "once")) ms = t > 80 && t < 80.034 ? 500 : 33.3; else if (!strcmp(how, "stall")) ms = t > 60 && t < 60.034 ? 3000 : 33.3; else ms = atof(how); }
        if (k == 899) early = lk_missed(0);
        In i; memset(&i, 0, sizeof i); i.dt = last; if (!go && k > 60) i.held = k % 8 < 4 ? A_ : 0; static int done; if (press && !done && t > 40) { done = 1; i.held = B_ | RIGHT_; printf("pressed at %ld\n", total); }
        frame = ms / 1000; begin = now; call = 0; in = 1; lk_frame(&i, pic); in = 0; if (!calls) calls = call; speak(begin + frame); last = frame;
    }
    printf("%-7s missing %u of %ld samples, %u of them in the first 30 s; ready %u to %u ms\n", how, lk_missed(0), total, early, least, most); if (calls < 14) printf("(only %d looks at the clock: shares are off)\n", calls); fclose(out); return 0; }
