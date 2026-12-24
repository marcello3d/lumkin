// Saving, old muted saves, the two menu items (each picked after five seconds in the menu) and the frame counter, tried on the Mac: see tools/pd-play.sh.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "check.h"
void lk_fail(const uint8_t *m, uint32_t line) { printf("FAILED at %s:%u\n", m, line); exit(1); }
int lk_save(uint8_t *, int); extern const int lk_save_len;
static uint32_t us; uint32_t lk_now(void) { return us; }
static uint8_t f[52 * 240]; static int16_t s[4096]; static double heard;
static void shot(const char *n) { char p[200]; snprintf(p, 200, "shots/%s.pbm", n); FILE *o = fopen(p, "wb"); fprintf(o, "P4\n400 240\n"); for (int y = 0; y < 240; y++) for (int x = 0; x < 50; x++) fputc(~f[y * 52 + x] & 255, o); fclose(o); }
static void go(int n, float dt, uint32_t held, uint32_t extra) { for (int k = 0; k < n; k++) { In i = { dt, 0, 0, 0, held, k ? 0 : extra }; if (held & UP_) i.y = 1; us = 0; lk_frame(&i, f); for (int left = dt * 44100; left > 0; left -= 256) { lk_sound(s, 256); for (int j = 0; j < 256; j++) heard += abs(s[j]); } } }
int main(void) {
  uint8_t a[256] = {0}, b[256] = {0}; lk_start(7, 0);
  for (int k = 0; k < 500; k++) { go(4, 1 / 30.f, A_, 0); go(4, 1 / 30.f, 0, 0); if (lk_save(a, 0)) { printf("the game itself saved after %d frames\n", k * 8); break; } }
  go(300, 1 / 30.f, 0, 0); printf("save now: %d\n", lk_save(a, 1)); FILE *o = fopen("shots/pet.sav", "wb"); fwrite(a, 1, lk_save_len, o); fclose(o);
  FILE *m = fopen("shots/muted.sav", "rb"); if (!m) { puts("no muted.sav yet"); return 0; } fread(b, 1, lk_save_len, m); fclose(m);
  lk_start(9, b); heard = 0; go(120, 1 / 30.f, 0, 0); printf("old muted pet: sound %s, title\n", heard > 1e6 ? "is on" : "IS OFF"); shot("t-title");
  
  go(1, 5.f, 0, 1); go(40, 1 / 30.f, 0, 0); shot("t-map"); go(1, 1 / 30.f, B_, 0); go(20, 1 / 30.f, 0, 0); shot("t-play");
  memset(b, 0, 256); if (!lk_save(b, 1)) puts("NOT SAVED"); int d = 0; for (int i = 4; i < 20; i++) if (a[i] != b[i]) d++; printf("pet read back: %d of 16 bytes of name, songs, bells and sound differ, byte 19 is %d and was %d\n", d, b[19], a[19]);
  go(12, .3f, 0, 0); shot("t-3fps"); go(30, 1 / 30.f, 0, 0); go(1, 5.f, 0, 4); go(45, 1 / 30.f, 0, 0); shot("t-egg"); return 0; }
