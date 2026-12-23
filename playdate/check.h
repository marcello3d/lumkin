enum { LEFT_ = 1, RIGHT_ = 2, UP_ = 4, DOWN_ = 8, B_ = 16, A_ = 32 };
typedef struct { float dt, x, y, crank; uint32_t held, extra; } In;
void lk_start(uint32_t, const uint8_t *); void lk_frame(const In *, uint8_t *); int lk_sound(int16_t *, int);
