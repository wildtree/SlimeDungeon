/* PC の上で本体を動かし、Rust 版と一コマずつ比べるための機械の層。
   使い方: slime プログラム.hdm ユーザ.hdm シナリオ.hdm|- 種 キーの並び 出力 何コマごと [書き出すコマ 先.raw] [full] */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ui.h"
static u8 vram[2][4][32000], *cp; static u16 pal_[16]; static int shown_; static u8 *img[3]; static char *path[3]; static int second = 1; static u16 keys; static long polls;
static u8 *fnt; int boot_drv = 0, drives = 2; u16 prog_sec; extern int g_full; u16 tick_; static int pg;
u16 hw_keys(void) { if (++polls > 2000000) { fprintf(stderr, "待ちつづけています\n"); exit(3); } return keys; }
u16 hw_ticks(void) { return tick_++; }
u8 *hw_page(int p) { pg = p; return cp = vram[p][0]; }
void hw_show(int p, const u16 *q) { shown_ = p; memcpy(pal_, q, 32); } void hw_pal(const u16 *q) { memcpy(pal_, q, 32); }
#define V(k) (vram[pg][k] + y * 80 + xb)
static void ck(int xb, int y, int n) { if (xb < 0 || y < 0 || y >= 400 || xb + n > 80 || n < 0) { fprintf(stderr, "画面の外: %d %d %d\n", xb, y, n); abort(); } }
void hw_mask(int xb, int y, const u8 *m, int n, int c) { int i, k; ck(xb, y, n); for (k = 0; k < 4; k++) for (i = 0; i < n; i++) if (c >> k & 1) V(k)[i] |= m[i]; else V(k)[i] &= ~m[i]; }
void hw_row(int xb, int y, const u8 *m, const u8 *p, int st, int n) { int i, k; ck(xb, y, n); for (k = 0; k < 4; k++, p += st) for (i = 0; i < n; i++) V(k)[i] = m ? (V(k)[i] & ~m[i]) | (p[i] & m[i]) : p[i]; }
void hw_cut(int xb, int y, const u8 *s, int wb, int n, int h, int fl, int and8) { u8 m[80]; int i; for (; h--; y++, s += wb * 5) { for (i = 0; i < n; i++) m[i] = s[i] & and8; if (fl >= 0) hw_mask(xb, y, m, n, fl); else hw_row(xb, y, m, s + wb, wb, n); } }
void hw_blk(int xb, int y, const u8 *p, int st, int ps, int n, int h) { for (; h--; y++, p += st) hw_row(xb, y, 0, p, ps, n); }
void hw_fill(int x0, int y0, int x1, int y1, int c, int pat) { int x, y, k; if (x0 < 0 || y0 < 0 || x1 > 640 || y1 > 400) abort(); for (y = y0; y < y1; y++) for (x = x0; x < x1; x++) if (!pat || !((x + y) & 1)) for (k = 0; k < 4; k++) { u8 *q = &vram[pg][k][y * 80 + (x >> 3)], b = 128 >> (x & 7); if (c >> k & 1) *q |= b; else *q &= ~b; } }
void hw_ank(int c, u8 *o) { memcpy(o, fnt + (c >= 32 && c < 127 ? c - 32 : 0) * 16, 16); }
void hw_kanji(u16 c, u8 *o) { const u8 *t = fnt + 95 * 16; int n = t[0] | t[1] << 8, i; for (i = 0; i < n; i++) if ((t[2 + i * 2] | t[3 + i * 2] << 8) == c) { memcpy(o, t + 2 + n * 2 + i * 32, 32); return; } fprintf(stderr, "字がない: %04x\n", c); memset(o, 255, 32); }
int hw_disk(int d, int wr, u16 s, int n, void *b) { u8 *p = img[d ? second : 0]; if (!p || s + n > 1232) return 1; if (wr) memcpy(p + s * 1024L, b, n * 1024L); else memcpy(b, p + s * 1024L, n * 1024L); return 0; }
int hw_ready(int d) { (void)d; return 0; }
void hw_song(int n) { (void)n; } void hw_se(int n) { (void)n; } void hw_vol(int b, int s) { (void)b; (void)s; }
static u8 *slurp(const char *p, long *n) { FILE *f = fopen(p, "rb"); u8 *b; long k; if (!f) { perror(p); exit(1); } fseek(f, 0, 2); k = ftell(f); rewind(f); b = malloc(k + 1); if (fread(b, 1, k, f) != (size_t)k) exit(1); fclose(f); if (n) *n = k; return b; }
static u8 px[256032];
static void frame(void) { int x, y, k; u8 *o = px; for (y = 0; y < 400; y++) for (x = 0; x < 640; x++) { int c = 0; for (k = 0; k < 4; k++) c |= (vram[shown_][k][y * 80 + (x >> 3)] >> (7 - (x & 7)) & 1) << k; *o++ = (u8)c; } for (k = 0; k < 16; k++) *o++ = (u8)pal_[k], *o++ = (u8)(pal_[k] >> 8); }
int main(int c, char **v) {
    long nk, i, dump = -1; u8 *ks; FILE *o; int every; char fp[300]; if (c < 8) return 2; for (i = 0; i < 3; i++) if (strcmp(v[1 + i], "-")) img[i] = slurp(path[i] = v[1 + i], 0); snprintf(fp, sizeof fp, "%s/../gen/font16.host", *v[0] ? (strrchr(v[0], '/') ? (*strrchr(v[0], '/') = 0, v[0]) : ".") : "."); fnt = slurp(fp, 0);
    ks = slurp(v[5], &nk); o = fopen(v[6], "w"); every = atoi(v[7]); if (c > 9) dump = atol(v[8]); g_full = c == 11 || c == 9;
    { u8 *r = img[0] + 5 * 1024; for (i = 0; i < 192; i++, r += 32) if (!memcmp(r, "ART     BIN", 11)) prog_sec = 9 + (r[26] | r[27] << 8); }
    mem_init(); { long kb = getenv("KB") ? atol(getenv("KB")) : 1000; mem_add(malloc(kb * 1024), kb * 1024); } exact = lib_fixed = 1; g_reset(); art_init(); if (img[2]) { second = 2; read_scn_disk(); second = 1; } heads_scan(); game_init((u32)strtoul(v[4], 0, 0));
    for (i = 0; i < nk; i++) { keys = ks[i]; polls = 0; game_tick(keys); if ((i + 1) % every == 0 || i + 1 == dump) { game_draw(); frame(); fprintf(o, "%ld %08x %08x %d\n", i + 1, fsum(SUM0, px, 256000) ^ fsum(SUM0, px + 256000, 32), seed, song); if (i + 1 == dump) { FILE *q = fopen(v[9], "wb"); fwrite(px, 1, sizeof px, q); fclose(q); break; } } }
    fclose(o); if (getenv("SAVEUSER")) { FILE *q = fopen(getenv("SAVEUSER"), "wb"); fwrite(img[1], 1, 1261568, q); fclose(q); } fprintf(stderr, "mem left %u\n", mem_left()); return 0; }
