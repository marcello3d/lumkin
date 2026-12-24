// Draws the speed test's five scenes on this Mac, exactly as the Playdate would, and saves them.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
extern void lk_start(uint32_t seed, const uint8_t *save); extern int lk_bench(uint32_t k); extern void lk_bench_frame(uint8_t *frame);
void lk_fail(const uint8_t *m, uint32_t line) { printf("FAILED at %s:%u\n", m, line); exit(1); }
uint32_t lk_now(void) { return 0; }
static uint8_t f[52 * 240];
int main(int n, char **a) { lk_start(7, 0);
  for (int k = 0; lk_bench(k); k++) { for (int i = 0; i < 10; i++) lk_bench_frame(f);
    char p[300]; snprintf(p, 300, "%s%d.pbm", a[1], k); FILE *o = fopen(p, "wb"); fprintf(o, "P4\n400 240\n"); for (int y = 0; y < 240; y++) for (int x = 0; x < 50; x++) fputc(f[y * 52 + x] ^ 255, o); fclose(o); }
  return 0; }
