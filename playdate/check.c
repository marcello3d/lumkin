// Runs the Playdate build without a Playdate: presses buttons and saves what the screen would show.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "check.h"
void lk_fail(const uint8_t *m, uint32_t line) { printf("FAILED at %s:%u\n", m, line); exit(1); }
uint32_t lk_now(void) { return 0; }
static uint8_t f[52 * 240];
static void shot(const char *n) { char p[200]; snprintf(p, 200, "../shots/%s.pbm", n); FILE *o = fopen(p, "wb"); fprintf(o, "P4\n400 240\n"); for (int y = 0; y < 240; y++) for (int x = 0; x < 50; x++) fputc(~f[y * 52 + x] & 255, o); fclose(o); }
int main(void) { lk_start(7, 0); In i; int16_t s[1024]; char n[20];
  for (int k = 0; k < 3000; k++) { memset(&i, 0, sizeof i); i.dt = 1.f / 30; int b = k / 15 % 8; if (k > 60) i.held = k < 900 ? (k % 8 < 4 ? A_ : 0) : (b < 5 ? UP_ : b == 5 ? (UP_ | RIGHT_) : b == 6 ? A_ : B_); if (i.held & UP_) i.y = 1; if (i.held & RIGHT_) i.x = 1; lk_frame(&i, f); lk_sound(s, 735); if (k % 300 == 45) { snprintf(n, 20, "pd%02d", k / 300); shot(n); } }
  puts("3000 frames drawn"); return 0; }
