/* X68000 の層。Human68k は使わず、IOCS とハードウェアだけで動く。画面は 768x512 の文字用 VRAM(4プレーン)のまん中 640x400 */
#include "ui.h"
#include "snd.h"
int iocs(int d0, int d1, int d2, int d3, const void *a1); extern char _end[]; void timer_v(void), vdisp_v(void); void opm_init(void);
int boot_drv, drives = 2; u16 prog_sec; volatile u16 vc, fcnt; static volatile u8 pend, latch; static u8 ppage; static u16 ppal[16];
#define W16(a) (*(volatile u16 *)(a))
#define TV ((u8 *)0xE00000)
#define PL 0x20000
#define KB ((volatile u8 *)0x800)
static u8 *base = TV + 56 * 128 + 8;
static inline int irq_off(void) { int s; __asm__ volatile("move.w %%sr,%0; ori.w #0x700,%%sr" : "=d"(s)); return s; } static inline void irq_set(int s) { __asm__ volatile("move.w %0,%%sr" : : "d"(s)); }
static int lk; void snd_lock(void) { lk = irq_off(); } void snd_unlock(void) { irq_set(lk); }
static u8 keybits(void) {
    static const u8 M[18][2] = {{0x3C, 1}, {0x44, 1}, {0x3E, 2}, {0x4C, 2}, {0x3B, 4}, {0x47, 4}, {0x3D, 8}, {0x49, 8}, {0x2B, 16}, {0x1D, 16}, {0x35, 16}, {0x4E, 16}, {0x2A, 32}, {0x01, 32}, {0x1F, 64}, {0x1E, 128}, {0x10, 128}, {0x10, 128}}; int i; u8 k = 0; for (i = 0; i < 18; i++) if (KB[M[i][0] >> 3] >> (M[i][0] & 7) & 1) k |= M[i][1]; return k; }
void vdisp(void) {
    if (pend) { int i; W16(0xE80016) = (u16)(ppage * 512); for (i = 0; i < 16; i++) { unsigned c = ppal[i], r = c >> 8 & 15, g = c >> 4 & 15, b = c & 15; W16(0xE82200 + i * 2) = (u16)((g << 1 | g >> 3) << 11 | (r << 1 | r >> 3) << 6 | (b << 1 | b >> 3) << 1); } pend = 0; } vc++; latch |= keybits(); }
u16 hw_ticks(void) { return vc; }
u16 hw_keys(void) { int s, j; u8 k; while (iocs(1, 0, 0, 0, 0)) iocs(0, 0, 0, 0, 0); s = irq_off(); k = (u8)(latch | keybits()); latch = 0; irq_set(s); j = ~iocs(0x3B, 0, 0, 0, 0) & 0x6F; return (u16)(k | (j & 15) | (j & 0x40 ? 16 : 0) | (j & 0x20 ? 32 : 0)); }
u8 *hw_page(int p) { while (pend) ; base = TV + (p * 512 + 56) * 128 + 8; return 0; }
void hw_show(int p, const u16 *q) { int i; while (pend) ; for (i = 0; i < 16; i++) ppal[i] = q[i]; ppage = (u8)p; pend = 1; }
void hw_pal(const u16 *q) { hw_show(ppage, q); }
void hw_mask(int xb, int y, const u8 *m, int n, int c) { u8 *d = base + y * 128 + xb; int i, k; for (k = 0; k < 4; k++, d += PL, c >>= 1) { const u8 *s = m; u8 *t = d; if (c & 1) { for (i = n; i; i--, t++) { u8 v = *s++; if (v) *t |= v; } } else for (i = n; i; i--, t++) { u8 v = *s++; if (v) *t &= (u8)~v; } } }
void hw_row(int xb, int y, const u8 *m, const u8 *p, int st, int n) { u8 *d = base + y * 128 + xb; int i, k; if (!m) { for (k = 0; k < 4; k++, d += PL, p += st) mcpy(d, p, n); return; }
    for (k = 0; k < 4; k++, d += PL, p += st) { const u8 *a = m, *s = p; u8 *t = d; for (i = n; i; i--, t++) { u8 v = *a++, w = *s++; if (v == 255) *t = w; else if (v) *t = (u8)((*t & ~v) | (w & v)); } } }
void hw_blk(int xb, int y, const u8 *p, int st, int ps, int n, int h) { u8 *d = base + y * 128 + xb; int j, k, i; for (k = 0; k < 4; k++, d += PL, p += ps) { const u8 *s = p; u8 *t = d; if (n == 3) for (j = h; j; j--, t += 128, s += st) t[0] = s[0], t[1] = s[1], t[2] = s[2]; else for (j = h; j; j--, t += 128, s += st) for (i = 0; i < n; i++) t[i] = s[i]; } }
void hw_cut(int xb, int y, const u8 *s, int wb, int n, int h, int fl, int and8) {
    u8 *d = base + y * 128 + xb; int k, r, i, st = wb * 5 - n; for (k = 0; k < 4; k++, d += PL) { const u8 *m = s, *p = s + wb * (k + 1); u8 *t = d; u8 z = (u8)and8;
        if (fl < 0) for (r = h; r; r--, m += st, p += st, t += 128 - n) for (i = n; i; i--, t++, p++) { u8 v = *m++ & z; if (v == 255) *t = *p; else if (v) *t = (u8)((*t & ~v) | (*p & v)); }
        else if (fl >> k & 1) for (r = h; r; r--, m += st, t += 128 - n) for (i = n; i; i--, t++) { u8 v = *m++ & z; if (v) *t |= v; }
        else for (r = h; r; r--, m += st, t += 128 - n) for (i = n; i; i--, t++) { u8 v = *m++ & z; if (v) *t &= (u8)~v; } } }
void hw_spr(int xb, int y, int sh, const u8 *s, int wb, int h, int fl) {
    u8 *d = base + y * 128 + xb; int j, k, i, st = wb * 5; for (k = 0; k < 4; k++, d += PL) { const u8 *m = s, *p = s + wb * (k + 1); u8 *t = d; int on = fl >> k & 1;
        for (j = h; j; j--, t += 128, m += st, p += st) for (i = 0; i < wb; i++) { u8 v = m[i], w; u16 a, b; if (!v) continue; w = fl < 0 ? p[i] : on ? 255 : 0; w &= v; a = (u16)((u16)(v << 8) >> sh); b = (u16)((u16)(w << 8) >> sh); t[i] = (u8)((t[i] & ~(a >> 8)) | b >> 8); if ((u8)a) t[i + 1] = (u8)((t[i + 1] & ~a) | (u8)b); } } }
static void edge(u8 *d, int h, u8 l, int c) { int k; for (k = 0; k < 4; k++, d += PL, c >>= 1) { u8 *t = d; int j; if (c & 1) for (j = h; j; j--, t += 128) *t |= l; else for (j = h; j; j--, t += 128) *t &= (u8)~l; } }
/* 一様な帯は、CRTC の同時書きこみで 1の面・0の面 をまとめて塗る */
void hw_fill(int x0, int y0, int x1, int y1, int c, int pat) {
    u8 *d = base + y0 * 128 + (x0 >> 3); u8 l = (u8)(255 >> (x0 & 7)), r = (u8)(255 << (7 - ((x1 - 1) & 7))); int n = ((x1 - 1) >> 3) - (x0 >> 3), k, y, i, h = y1 - y0; if (!n) l &= r;
    if (pat) { for (k = 0; k < 4; k++, d += PL) { u8 *t = d, q = (u8)(y0 & 1 ? 0x55 : 0xAA); int on = c >> k & 1; for (y = h; y; y--, t += 128, q = (u8)~q) { u8 a = l & q, b = r & q, *e = t + 1; if (on) { t[0] |= a; for (i = n - 1; i > 0; i--) *e++ |= q; if (n) t[n] |= b; } else { u8 z = (u8)~q; t[0] &= (u8)~a; for (i = n - 1; i > 0; i--) *e++ &= z; if (n) t[n] &= (u8)~b; } } } return; }
    if (!n || l != 255) { edge(d, h, l, c); if (!n) return; d++; n--; } if (r != 255) { edge(d + n, h, r, c); n--; } if (++n <= 0) return;
    for (k = 0; k < 2; k++) { u32 w = k ? 0 : 0xFFFFFFFFUL; u8 *t = d; int s = k ? ~c & 15 : c & 15; if (!s) continue; W16(0xE8002A) = (u16)(0x100 | s << 4);
        for (y = h; y; y--, t += 128) { u8 *e = t; i = n; if ((long)e & 1) *e++ = (u8)w, i--; for (; i >= 16; i -= 16, e += 16) ((u32 *)e)[0] = w, ((u32 *)e)[1] = w, ((u32 *)e)[2] = w, ((u32 *)e)[3] = w; for (; i >= 4; i -= 4, e += 4) *(u32 *)e = w; while (i-- > 0) *e++ = (u8)w; } }
    W16(0xE8002A) = 0; }
/* 絵の1行。表は 4つの組 x 256 x 4バイト */
void unpic(const u8 *s, u8 *q, int wb) { extern const u8 *unpic_tab; const u32 *t = (const u32 *)unpic_tab; u8 *q1 = q + wb, *q2 = q1 + wb, *q3 = q2 + wb; int i; for (i = wb; i; i--) { u32 v = t[*s++]; v |= t[256 + *s++]; v |= t[512 + *s++]; v |= t[768 + *s++]; *q3++ = (u8)v; *q1++ = (u8)(v >> 16); v >>= 8; *q2++ = (u8)v; *q++ = (u8)(v >> 16); } }
void hw_ank(int c, u8 *o) { static u16 b[20]; iocs(0x19, 8 << 16 | c, 0, 0, b); mcpy(o, b + 2, 16); }
void hw_kanji(u16 c, u8 *o) { static u16 b[20]; iocs(0x19, 8L << 16 | c, 0, 0, b); mcpy(o, b + 2, 32); }
/* ---- ディスク */
static int drv(int d) { return (0x90 + d) << 8; }
int hw_disk(int d, int wr, u16 s, int n, void *vb) { u8 *b = vb; while (n) { int k = 16 - (s & 15), t; long r; if (k > n) k = n; for (t = 0; ; t++) { if (wr && iocs(0x4E, drv(d), 0, 0, 0) & 8) return 2; r = iocs(wr ? 0x45 : 0x46, drv(d) | 0xF0, 3L << 24 | (long)(s >> 4) << 16 | (s & 8) << 5 | ((s & 7) + 1), (long)k << 10, b); if (!(r & 0xC0000000L)) break; if (t == 3 || !(iocs(0x4E, drv(d), 0, 0, 0) & 2)) return 1; iocs(0x47, drv(d) | 0x70, 0, 0, 0); } b += (long)k << 10; s = (u16)(s + k); n -= k; } return 0; }
int hw_ready(int d) { static u8 gone[2]; int g = !(iocs(0x4E, drv(d), 0, 0, 0) & 2); d &= 1; if (g != gone[d]) { gone[d] = (u8)g; return 1; } return 0; }
void main68(void) {
    u16 t, last; int sg = -1, n, i; u32 a, sd; W16(0xE82600) = 0; for (n = 0; n < 4; n++) mset(TV + (long)n * PL, 0, PL); W16(0xE80014) = 0; W16(0xE80016) = 0; W16(0xE8002A) = 0;
    a = ((u32)_end + 15) & ~15UL; mem_init(); mem_add((void *)a, 0x100000UL - a); snd_init(); opm_init(); iocs(0x6C, 1, 0, 0, vdisp_v); iocs(0x6B, 7 << 8 | 100, 0, 0, timer_v); W16(0xE82600) = 0x20;
    sd = (u32)iocs(0x56, 0, 0, 0, 0) * 31 + (u32)iocs(0x54, 0, 0, 0, 0) * 7; (void)i; g_reset(); art_init(); heads_scan();
#ifdef PROF
    sd = vc = 0;
#endif
    game_init(sd ^ vc); last = vc;
    for (;;) { t = vc; n = (u16)(t - last); if (!n) continue; last = t; if (n > lag) n = lag; lag = 4; while (n--) { game_tick(hw_keys()); if (song != sg) hw_song(sg = song); } game_draw(); fcnt++;
#ifdef PROF
        D.nf = 0;
#endif
    } }
