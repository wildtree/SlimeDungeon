/* PC-9801VM2(16色ボード・PC-9801-26K)の層。DOS は使わず、本体の BIOS(INT 18h/1Bh/1Ch)とI/Oだけで動く */
#include <i86.h>
#include <conio.h>
#include "ui.h"
#include "snd.h"
int boot_drv, drives = 2; u16 prog_sec, heap_seg; extern void __cdecl far gc_off(void);
/* この版に入っている Open Watcom の実行時ライブラリの断り書き(ライセンスの決まりで、本体の中にも置く) */
const char watcom_notice[] = "Contains parts of the Open Watcom C runtime library, under the Sybase Open Watcom Public License 1.0. Source: https://github.com/open-watcom/open-watcom-v2 - see LICENSE.TXT";
volatile u16 vc, fcnt; static volatile u8 pend, latch; static u8 ppage; static u16 ppal[16], pshown[16];
/* ---- 割り込み: 1/200秒の時計と、画面の書きかえの合図 */
static void __interrupt far timer(void) { snd_tick(); outp(0x00, 0x20); }
static u8 far *const kb = (u8 far *)0x0000052AL;
static u8 keybits(void) {
    static const u8 M[16][2] = {{0x3A, 1}, {0x43, 1}, {0x3D, 2}, {0x4B, 2}, {0x3B, 4}, {0x46, 4}, {0x3C, 8}, {0x48, 8}, {0x2A, 16}, {0x1C, 16}, {0x34, 16}, {0x29, 32}, {0x00, 32}, {0x1E, 64}, {0x1D, 128}, {0x0F, 128}}; int i; u8 k = 0; for (i = 0; i < 16; i++) if (kb[M[i][0] >> 3] >> (M[i][0] & 7) & 1) k |= M[i][1]; return k; }
static void __interrupt far crtv(void) {
    if (pend) { int i; outp(0xA4, ppage); for (i = 0; i < 16; i++) if (ppal[i] != pshown[i]) { u16 c = pshown[i] = ppal[i]; outp(0xA8, i); outp(0xAA, c >> 4 & 15); outp(0xAC, c >> 8); outp(0xAE, c & 15); } pend = 0; }
    vc++; latch |= keybits(); outp(0x64, 0); outp(0x00, 0x20); }
u16 hw_ticks(void) { return vc; }
/* 26K につないだジョイスティックも使える */
extern int opn; void opn_w(int r, int v); int opn_r(int r);
static u8 pad(void) { int v; if (!opn) return 0; _disable(); opn_w(15, 0x8F); v = ~opn_r(14) & 0x3F; _enable(); return v == 0x3F ? 0 : (u8)v; }
u16 hw_keys(void) { union REGPACK r; u8 k; for (;;) { r.x.ax = 0x0100; intr(0x18, &r); if (!r.h.bh) break; r.x.ax = 0; intr(0x18, &r); } _disable(); k = latch | keybits(); latch = 0; _enable(); return k | pad(); }
/* ---- 画面 */
u8 *hw_page(int p) { while (pend) ; outp(0xA6, p); return 0; }
void hw_show(int p, const u16 *q) { int i; while (pend) ; for (i = 0; i < 16; i++) ppal[i] = q[i]; ppage = (u8)p; pend = 1; }
void hw_pal(const u16 *q) { int i; while (pend) ; for (i = 0; i < 16; i++) ppal[i] = q[i]; pend = 1; }
void hw_ank(int c, u8 *o) { int i; outp(0x68, 0x0B); outp(0xA1, c); outp(0xA3, 0); for (i = 0; i < 16; i++) outp(0xA5, i), o[i] = (u8)inp(0xA9); outp(0x68, 0x0A); }
void hw_kanji(u16 c, u8 *o) {
    u8 h = (u8)(c >> 8), l = (u8)c; int i; h = (u8)((h < 0xA0 ? h - 0x81 : h - 0xC1) * 2 + 0x21); if (l >= 0x9F) h++, l -= 0x7E; else l -= l >= 0x80 ? 0x20 : 0x1F;
    outp(0x68, 0x0B); outp(0xA1, l); outp(0xA3, h - 0x20); for (i = 0; i < 16; i++) { outp(0xA5, i | 0x20); *o++ = (u8)inp(0xA9); outp(0xA5, i); *o++ = (u8)inp(0xA9); } outp(0x68, 0x0A); }
/* ---- ディスク。一度に読み書きするのは両面(16KB)まで。DMA は64KBの区切りをまたげないので、またぐときは小さな置き場を通す */
static u8 *bounce;
static int fd(int op, int d, u16 s, int n, u8 far *b) { union REGPACK r; int k; for (k = 0; k < 4; k++) { r.h.ah = (u8)op; r.h.al = (u8)(0x90 | d); r.w.bx = n << 10; r.h.cl = (u8)(s >> 4); r.h.ch = 3; r.h.dh = (u8)(s >> 3 & 1); r.h.dl = (u8)((s & 7) + 1); r.w.es = FP_SEG(b); r.w.bp = FP_OFF(b); intr(0x1B, &r); if (!(r.w.flags & 1)) return 0; if ((r.h.ah & 0xF0) == 0x70) return 2; if ((r.h.ah & 0xF0) == 0x60) return 1; r.h.ah = 7; r.h.al = (u8)(0x90 | d); intr(0x1B, &r); } return 1; }
int hw_disk(int d, int wr, u16 s, int n, void *vb) {
    u8 *b = vb; while (n) { u32 a = ((u32)FP_SEG(b) << 4) + FP_OFF(b); int k = 16 - (s & 15), r; u8 *t = b; if (k > n) k = n; if ((a & 0xFFFF) + ((u32)k << 10) > 0x10000UL) { k = (int)((0x10000UL - (a & 0xFFFF)) >> 10); if (!k) k = 1, t = bounce; }
        if (t != b && wr) mcpy(t, b, 1024); if ((r = fd(wr ? 0xF5 : 0xF6, d, s, k, t)) != 0) return r; if (t != b && !wr) mcpy(b, t, 1024); a += (u32)k << 10; b = MK_FP((u16)(a >> 4), (u16)a & 15); s += k; n -= k; } return 0; }
int hw_ready(int d) { static u8 gone[2]; union REGPACK r; int g; r.x.ax = 0x0490 | d; intr(0x1B, &r); g = (r.h.ah & 0xF0) == 0x60 || (r.w.flags & 1 && r.h.ah >= 0x40); d &= 1; if (g != gone[d]) { gone[d] = (u8)g; return 1; } return 0; }

void main98(void) {
    union REGPACK r; u16 t, last = 0, clk; int sg = -1, n; u8 cal[6]; u8 far *b501 = (u8 far *)0x00000501L; u32 a, top = 0xA0000UL, sd = 1;
    r.h.ah = 0x0D; intr(0x18, &r); r.h.ah = 0x42; r.h.ch = 0xC0; intr(0x18, &r); outp(0x6A, 1); outp(0x7C, 0); outp(0xA4, 0); outp(0xA6, 0); for (n = 0; n < 16; n++) outp(0xA8, n), outp(0xAA, 0), outp(0xAC, 0), outp(0xAE, 0); hw_page(1); hw_fill(0, 0, 640, 400, 0, 0); hw_page(0); hw_fill(0, 0, 640, 400, 0, 0); r.h.ah = 0x40; intr(0x18, &r);
    r.h.ah = 0; r.w.es = FP_SEG(cal); r.w.bx = FP_OFF(cal); intr(0x1C, &r); for (n = 0; n < 6; n++) sd = sd * 31 + cal[n];
    a = (u32)heap_seg << 4; a = (a + 1023) & ~1023UL; bounce = MK_FP((u16)(a >> 4), 0); a += 1024; mem_init(); mem_add(MK_FP((u16)(a >> 4), 0), top - a);
    { extern void opn_init(void); opn_init(); } snd_init(); clk = *b501 & 0x80 ? 9984 : 12288; _disable(); *(void (__interrupt far * far *)(void))(8L * 4) = timer; *(void (__interrupt far * far *)(void))(10L * 4) = crtv; outp(0x77, 0x36); outp(0x71, clk & 255); outp(0x71, clk >> 8); outp(0x02, inp(0x02) & ~5); outp(0x64, 0); _enable();
    g_reset(); art_init(); heads_scan(); 
#ifdef PROF
    sd = vc = 0;
#endif
    game_init(sd ^ vc); last = vc;
    for (;;) { t = vc; n = (int)(t - last); if (n <= 0) continue; last = t; if (n > lag) n = lag; lag = 4; while (n--) { game_tick(hw_keys()); if (song != sg) hw_song(sg = song); } game_draw(); fcnt++;
#ifdef PROF
        D.nf = 0;
#endif
    } }
