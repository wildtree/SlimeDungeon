/* OPM(YM2151): 曲に 0-3、効果音に 4-7。SSG はないので、効果音も FM で似せる */
#include "snd.h"
#define OA (*(volatile u8 *)0xE90001)
#define OD (*(volatile u8 *)0xE90003)
static u8 vo[8]; static void w(int r, int v) { while (OD & 0x80) ; OA = (u8)r; __asm__ volatile("nop;nop;nop"); while (OD & 0x80) ; OD = (u8)v; }
/* 効果音の音色: ひとつ目は正弦、次は矩形に似せたもの、ノイズ */
static const u8 SV[3][25] = {{7, 1, 1, 1, 1, 127, 127, 127, 0, 31, 31, 31, 31, 0, 0, 0, 0, 0, 0, 0, 0, 15, 15, 15, 15}, {4, 2, 6, 1, 1, 30, 127, 0, 127, 31, 31, 31, 31, 0, 0, 0, 0, 0, 0, 0, 0, 15, 15, 15, 15}, {7, 1, 1, 1, 1, 127, 127, 127, 0, 31, 31, 31, 31, 0, 0, 0, 0, 0, 0, 0, 0, 15, 15, 15, 15}};
void opm_init(void) { int i; w(1, 2); w(1, 0); w(0x0F, 0); w(0x14, 0); w(0x18, 0); w(0x19, 0); w(0x19, 0x80); w(0x1B, 0); for (i = 0; i < 8; i++) w(8, i), vo[i] = 255; for (i = 0x60; i < 0x80; i++) w(i, 127); }
static void voice(int c, int t, const u8 *v) { int g, s; if (vo[c] == t) return; vo[c] = (u8)t; w(8, c); w(0x20 + c, 0xC0 | *v++); w(0x38 + c, 0); for (g = 0x40; g < 0x100; g += 0x20) for (s = 0; s < 32; s += 8) w(g + s + c, *v++); }
static void pitch(int c, unsigned p) { static const u8 N12[12] = {0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14}; int q = (int)p - 123 - 13 * 64, o; if (q < 0) q = 0; if (q > 8 * 768 - 1) q = 8 * 768 - 1; o = q / 768; q %= 768; w(0x30 + c, (q & 63) << 2); w(0x28 + c, o << 4 | N12[q >> 6]); }
void fm_att(int c, int t, int a) { const u8 *v = VOICE[t] + 5; int k = v[2] + a, m = v[3] + a; w(0x70 + c, MIN(k, 127)); w(0x78 + c, MIN(m, 127)); }
void fm_on(int c, int key, int t, int a) { voice(c, t, VOICE[t]); fm_att(c, t, a); pitch(c, key * 64u); w(8, 0x78 | c); }
void fm_off(int c) { w(8, c); }
void se_set(int c, unsigned p, int tone, int l, int st) { int a = (15 - l) * 4 + 8; c += 4; if (l <= 0) a = 127; if (tone == 3) { voice(c, 2, VOICE[2]); w(0x70 + c, MIN(a + 6, 127)); w(0x78 + c, MIN(a + 6, 127)); } else { voice(c, 10 + tone, SV[tone]); if (tone == 1) w(0x70 + c, a); else w(0x78 + c, a); } if (tone == 2) { int k = (int)(p / 64), f = 31 - (k - 60) / 2; w(0x0F, 0x80 | (f < 0 ? 0 : f > 31 ? 31 : f)); } pitch(c, p); if (st) { w(8, c); w(8, 0x78 | c); } }
void se_off(int c) { c += 4; w(0x70 + c, 127); w(0x78 + c, 127); w(8, c); if (c == 7) w(0x0F, 0); }
