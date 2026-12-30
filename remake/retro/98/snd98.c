/* OPN(YM2203): FM 3音と SSG 3音 */
#include <conio.h>
#include <i86.h>
#include "snd.h"
int opn; static u8 mix = 0xBF;
static void wait_(void) { int i; for (i = 0; i < 40 && inp(0x188) & 0x80; i++) ; }
void opn_w(int r, int v) { wait_(); outp(0x188, r); wait_(); outp(0x18A, v); }
int opn_r(int r) { wait_(); outp(0x188, r); wait_(); return inp(0x18A); }
void snd_lock(void) { _disable(); } void snd_unlock(void) { _enable(); }
static u8 vo[3] = {255, 255, 255};
void opn_init(void) { int i; opn = inp(0x188) != 0xFF; if (!opn) return; outp(0x188, 0x2F); outp(0x188, 0x2D); opn_w(0x27, 0); for (i = 0; i < 3; i++) opn_w(0x28, i), opn_w(8 + i, 0); opn_w(7, mix); }
static void voice(int c, int t) { const u8 *v = VOICE[t]; int g, s; if (vo[c] == t) return; vo[c] = (u8)t; opn_w(0xB0 + c, *v++); for (g = 0x30; g < 0x90; g += 0x10) for (s = 0; s < 16; s += 4) opn_w(g + s + c, *v++); }
void fm_att(int c, int t, int a) { const u8 *v = VOICE[t] + 5; int k = v[2] + a, m = v[3] + a; if (!opn) return; opn_w(0x48 + c, MIN(k, 127)); opn_w(0x4C + c, MIN(m, 127)); }
void fm_on(int c, int key, int t, int a) { u16 f; if (!opn) return; voice(c, t); fm_att(c, t, a); f = (u16)(FNUM[key % 12] | (key / 12 - 1) << 11); opn_w(0xA4 + c, f >> 8); opn_w(0xA0 + c, f & 255); opn_w(0x28, 0xF0 | c); }
void fm_off(int c) { if (opn) opn_w(0x28, c); }
void se_set(int c, unsigned p, int tone, int l, int st) { u16 t; int o; u8 m; (void)st; if (!opn) return; if (p < 24 * 64) p = 24 * 64; p -= 24 * 64; o = p / 768; t = TPER[p % 768 >> 4] >> o; if (tone == 2) { t >>= 1; opn_w(6, t > 31 ? 31 : t < 1 ? 1 : t); m = (u8)((mix | 1 << c) & ~(8 << c)); } else { opn_w(c * 2, t & 255); opn_w(c * 2 + 1, t >> 8); m = (u8)((mix | 8 << c) & ~(1 << c)); } if (m != mix) opn_w(7, mix = m); opn_w(8 + c, l); }
void se_off(int c) { if (opn) { opn_w(8 + c, 0); opn_w(7, mix |= (u8)(9 << c)); } }
