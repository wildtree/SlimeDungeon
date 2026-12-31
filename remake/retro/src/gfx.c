#include "gfx.h"
#ifdef __WATCOMC__
#include <i86.h>
/* 64KBをこえる絵の中の番地 */
static u8 *huge_at(u8 *b, u32 o) { o += FP_OFF(b); return MK_FP(FP_SEG(b) + (u16)(o >> 4), (u16)o & 15); }
#else
#define huge_at(b, o) ((b) + (o))
#endif

/* ================================================================ 素材 */
static u8 *small, *big[N_BIG]; static u16 used[N_BIG], clk; static u8 *shapes, *f12;
static u8 *picz[N_PIC]; static u16 picu[N_PIC]; static int picnow = -1;
static u8 *picb[N_PIC];
static void dread(u16 s, int n, void *b);
/* art.bin の off から n バイト。端の半端なセクタもふくめて一続きに読む(分けて読むと、そのたびに円盤がひと回りする)。*base は返す場所 */
static u8 *art_read(u32 off, u32 n, u8 **base) { int o = (int)(off & 1023), m = (int)((n + o + 1023) >> 10); u8 *b = *base = mem_get((u32)m << 10); if (!b) return 0; dread(prog_sec + (u16)(off >> 10), m, b); return b + o; }
/* 塊を一つほどく。戻り値は次の塊 */
extern const u8 * HWC unlz(const u8 *s, u8 *d);
#ifndef FAST_UNLZ
const u8 *unlz(const u8 *s, u8 *d) {
    u16 n = s[0] | s[1] << 8; const u8 *e; u8 f = 0; int b = 0; s += 2; e = s + n;
    while (s < e) { if (!b) f = *s++, b = 8; if (f & 1) *d++ = *s++; else { u16 k = s[0] | (u16)(s[1] >> 4) << 8; int l = s[1] & 15; const u8 *q = d - k; s += 2; if (l == 15) l += *s++; l += 3; while (l--) *d++ = *q++; } f >>= 1; b--; }
    return s; }
#endif
static u8 *load(u32 off, u32 zn, u32 n) { u8 *z, *d = mem_get(n), *o = d; const u8 *s; if (!d) return 0; if (!(s = art_read(off, zn, &z))) { mem_free(d); return 0; } for (;;) { s = unlz(s, o); if (n <= 16000) break; n -= 16000; o = huge_at(o, 16000); } mem_free(z); return d; }
static int art_drop(void) {         /* いちばん長く使っていない絵を捨てる */
    int i, k = -1, pk = -1; u16 a = 0; for (i = 0; i < N_BIG; i++) if (big[i] && (u16)(clk - used[i]) > a) a = (u16)(clk - used[i]), k = i; for (i = 0; i < N_PIC; i++) if (picz[i] && i != picnow && (u16)(clk - picu[i]) > a) a = (u16)(clk - picu[i]), k = -1, pk = i;
    if (k >= 0) { mem_free(big[k]); big[k] = 0; return 1; } if (pk >= 0) { mem_free(picb[pk]); picz[pk] = 0; return 1; } return 0; }
void art_init(void) { small = load(0, SMALL_Z, SMALL_LEN); shapes = load(SHAPE_OFF, SHAPE_Z, SHAPE_LEN); f12 = load(F12_OFF, F12_Z, F12_LEN); mem_need = art_drop; }
void art_need(int s) { if (s >= N_SMALL && !big[s - N_SMALL]) { const BigT *b = &BIG[s - N_SMALL]; big[s - N_SMALL] = load(b->off, b->len, (u32)(b->w >> 3) * b->h * 5); used[s - N_SMALL] = clk; } }
static const u8 *spr_get(int s, int *w, int *h) { if (s < N_SMALL) { *w = SMALL[s].w; *h = SMALL[s].h; return small + SMALL[s].off; } art_need(s); s -= N_SMALL; used[s] = clk; *w = BIG[s].w; *h = BIG[s].h; return big[s]; }
int spr_id(const char *n) { int i; for (i = 0; i < N_SPR; i++) if (!scmp(SPR_NAME[i], n)) return i; return -1; }
static int bdp = -1;
static u8 *pic_get(int p) { if (!picz[p]) { u8 *d = art_read(PICT[p].off, PICT[p].len, &picb[p]); if (!d) return 0; picz[p] = d; } picu[p] = clk; picnow = p; return picz[p]; }

/* ================================================================ 命令の並び */
enum { O_RECT, O_SHADE, O_FRAME, O_WIN, O_TEXT, O_T12, O_OUT, O_PIC, O_SPR, O_BIG, O_MELT, O_BADGE, O_MAP };
typedef struct { u8 op, c; i16 x, y, w, h, a, b; const void *p; } Op;
#define MAXOP 620
#define STR 7000
typedef struct { int n, sn; Op o[MAXOP]; char s[STR]; Cell map[256]; Badge bd[24]; int bn; u8 any; } List;
static List *cur, *ls[2], *spare; static int page; static u16 pal[16], shown[16];
static u8 dirty[50][40], drow[50]; /* 描き直す所。16x8 ドットのます。drow: その行にあるか */
static int cx0, cy0, cx1, cy1;
static Op *put(int op, int x, int y, int w, int h, int c) { Op *o; if (cur->n >= MAXOP) return 0; if (x >= 640 || y >= 400 || x + w <= 0 || y + h <= 0) return 0; o = &cur->o[cur->n++]; o->op = (u8)op; o->c = (u8)c; o->x = x; o->y = y; o->w = w; o->h = h; o->a = o->b = 0; o->p = 0; return o; }
static const char *sput(const char *s) { int n = slen(s) + 1; char *d; if (cur->sn + n > STR) return ""; d = cur->s + cur->sn; mcpy(d, s, n); cur->sn += n; return d; }
void g_reset(void) { int i; if (!spare) { spare = mem_get(sizeof(List)); for (i = 0; i < 2; i++) ls[i] = mem_get(sizeof(List)); } ls[0]->any = ls[1]->any = 0; }
void g_begin(void) { cur = spare; cur->n = cur->sn = cur->bn = 0; clk++; }
void d_master(void) { mcpy(pal, MASTER, 32); }
void d_env(const u16 *e) { d_master(); pal[3] = e[0]; pal[14] = e[1]; pal[15] = e[2]; }
void d_picpal(int p) { mcpy(pal, PICT[p].pal, 32); }
void d_tint(int c) { int i, k; u16 t = pal[c]; for (i = 0; i < 16; i++) { u16 v = 0; for (k = 0; k < 12; k += 4) v |= (u16)((((pal[i] >> k & 15) * 5 + (t >> k & 15) * 3) >> 3) << k); pal[i] = v; } }
void d_rect(int x, int y, int w, int h, int c) { if (w > 0 && h > 0) put(O_RECT, x, y, w, h, c); }
void d_clear(int c) { d_rect(0, 0, 640, 400, c); }
void d_shade(int x, int y, int w, int h, int c) { put(O_SHADE, x, y, w, h, c); }
void d_frame(int x, int y, int w, int h, int c) { put(O_FRAME, x, y, w, h, c); }
void d_win(int x, int y, int w, int h) { put(O_WIN, x, y, w, h, 1); }
void d_title(int x, int y, const char *s) { int w = tw(s) + 16; d_rect(x, y, w, 18, 1); d_frame(x, y, w, 18, 8); d_text(x + 8, y + 1, s, 8); }
int d_text(int x, int y, const char *s, int c) { int w = tw(s); Op *o; if (w && (o = put(O_TEXT, x, y, w, 16, c))) o->p = sput(s); return x + w; }
int d_text12(int x, int y, const char *s, int c) { int w = tw12(s); Op *o; if (w && (o = put(O_T12, x, y, w, 12, c))) o->p = sput(s); return x + w; }
void d_texto(int x, int y, const char *s, int c) { Op *o = put(O_OUT, x - 1, y - 1, tw(s) + 2, 18, c); if (o) o->p = sput(s); }
void d_textr(int x, int y, const char *s, int c) { d_text(x - tw(s), y, s, c); }
void d_textc(int x, int y, const char *s, int c) { d_text(x - tw(s) / 2, y, s, c); }
int d_para(int x, int y, int cols, const char *s, int c) { Line l[MAXL]; int i, n = wrap(s, cols, l); for (i = 0; i < n; i++) d_text(x, y, lstr(&l[i]), c), y += 18; return y; }
int d_para12(int x, int y, int cols, const char *s, int c) { Line l[MAXL]; int i, n = wrap(s, cols, l); for (i = 0; i < n; i++) d_text12(x, y, lstr(&l[i]), c), y += 14; return y; }
void d_bar(int x, int y, int w, int h, N v, N m, int c) { int k = m > 0 ? (int)((w - 2) * nclamp(v, 0, m) / m) : 0; d_rect(x, y, w, h, 0); d_frame(x, y, w, h, 2); if (v > 0) d_rect(x + 1, y + 1, MAX(k, 1), h - 2, c); }
void d_pic(int p) { Op *o = put(O_PIC, 0, 0, PICT[p].w, PICT[p].h, 0); if (o) o->a = p; }
void d_sprx(int id, int x, int y, int fl, int sq) { int w, h; Op *o; if (id < N_SMALL) w = SMALL[id].w, h = SMALL[id].h; else w = BIG[id - N_SMALL].w, h = BIG[id - N_SMALL].h; if (h - sq > 0 && (o = put(O_SPR, x, y + sq, w, h - sq, 0))) o->a = id, o->b = fl; }
void d_spr(int id, int x, int y) { d_sprx(id, x, y, -1, 0); }
void d_big(int id, int x, int y, int fl, int sq, int melt) { int w = BIG[id - N_SMALL].w * 2, h = BIG[id - N_SMALL].h * 2, nh = melt > 0 ? h * (20 - melt) / 20 : h - sq; Op *o; if (nh < 2) nh = 2; if ((o = put(O_BIG, x, y + h - nh, w, nh, melt))) o->a = id, o->b = fl; }
void d_melt(int id, int x, int y, int t) { int w = BIG[id - N_SMALL].w, h = BIG[id - N_SMALL].h, nh = h * (20 - t) / 20; Op *o; if (nh < 2) nh = 2; if ((o = put(O_MELT, x, y + h - nh, w, nh, t))) o->a = id; }
void d_badge(int x, int y, int z, const Badge *b, int grade, int gl) { Op *o; if (cur->bn >= 24) return; if (!(o = put(O_BADGE, x, y, 48 * z, 48 * z, z))) return; cur->bd[cur->bn] = *b; o->p = &cur->bd[cur->bn++]; o->a = grade; o->b = gl; if (!grade) d_textc(x + 24 * z, z > 1 ? y + 24 * z - 8 : y + 16, "？", 2); }
void d_map(const Cell *c) { mcpy(cur->map, c, sizeof cur->map); put(O_MAP, 8, 8, 384, 384, 0); }

/* ================================================================ 描く */
static u8 mb[84], rb[5][84];
static void cfill(int x, int y, int w, int h, int c, int pat) { int x1 = x + w, y1 = y + h; if (x < cx0) x = cx0; if (y < cy0) y = cy0; if (x1 > cx1) x1 = cx1; if (y1 > cy1) y1 = cy1; if (x < x1 && y < y1) hw_fill(x, y, x1, y1, c, pat); }
static void cframe(int x, int y, int w, int h, int c) { cfill(x + 1, y, w - 2, 1, c, 0); cfill(x + 1, y + h - 1, w - 2, 1, c, 0); cfill(x, y + 1, 1, h - 2, c, 0); cfill(x + w - 1, y + 1, 1, h - 2, c, 0); }

/* 16ドットの字は本体のROMから。よく使うものは手もとに置く */
static u16 gk[128]; static u8 gb[128][32];
static const u8 *kanji(u16 c) { int i = (c ^ c >> 7) & 127; if (gk[i] != c) { gk[i] = c; if (c < 256) hw_ank(c, gb[i]); else hw_kanji(c, gb[i]); } return gb[i]; }
/* 12ドットの字。表にないものは、16ドットの字を4つに3つの割で縮める */
static const u8 *g12(u16 c) {
    static u16 sk[16]; static u8 sg[16][24]; const u8 *t = f12, *k; int lo = 0, hi = F12_N, r, i; u8 *o; if (c < 128) return f12 + (c - 32) * 12;
    t += 95 * 12; while (lo < hi) { int m = (lo + hi) >> 1; u16 v = t[m * 2] | t[m * 2 + 1] << 8; if (v == c) return t + F12_N * 2 + m * 24; if (v < c) lo = m + 1; else hi = m; }
    i = (c ^ c >> 4) & 15; o = sg[i]; if (sk[i] == c) return o; sk[i] = c; mset(o, 0, 24); k = kanji(c);
    for (r = 0; r < 16; r++) { u16 v = (u16)(k[r * 2] << 8 | k[r * 2 + 1]), z = 0; int b, y = r * 3 / 4; for (b = 0; b < 16; b++) if (v << b & 0x8000) z |= (u16)(0x8000 >> (b * 3 / 4)); o[y * 2] |= (u8)(z >> 8); o[y * 2 + 1] |= (u8)z; } return o; }
/* 一行ぶんの字を、点の並びにしてから一度に置く */
static u8 tb[16][84];
static void ctext(int x, int y, const char *s, int c, int h) {
    int fw = h == 16 ? 8 : 6, bx, sh, x0, x1, r, n; const char *q = s; int px;
    if (y >= cy1 || y + h <= cy0 || x >= cx1) return; px = x; while (*q && px + (LEAD(*q) ? fw * 2 : fw) <= cx0) { px += LEAD(*q) ? fw * 2 : fw; q += LEAD(*q) ? 2 : 1; } if (!*q) return;
    x0 = px < 0 ? 0 : px >> 3; n = ((px + slen(q) * fw + 7) >> 3); if (n > (cx1 + 7) >> 3) n = (cx1 + 7) >> 3; n -= x0; if (n <= 0) return; for (r = 0; r < h; r++) mset(tb[r], 0, n + 3);
    for (; *q && px < cx1; ) { u16 k; const u8 *g; int w; if (LEAD(*q)) k = (u16)((u8)q[0] << 8 | (u8)q[1]), q += 2, w = fw * 2; else k = (u8)*q++, w = fw; if (k == ' ' || k == 0x8140 || px < 0) { px += w; continue; }
        g = h == 16 ? kanji(k) : g12(k); if (g) { bx = (px >> 3) - x0; sh = px & 7;
            if (w <= 8) { for (r = 0; r < h; r++) { u16 v = (u16)((u16)g[r] << 8 >> sh); tb[r][bx] |= (u8)(v >> 8); tb[r][bx + 1] |= (u8)v; } }
            else if (!sh) { for (r = 0; r < h; r++, g += 2) tb[r][bx] |= g[0], tb[r][bx + 1] |= g[1]; }
            else for (r = 0; r < h; r++, g += 2) { u16 v = (u16)(g[0] << 8 | g[1]); u8 *t = tb[r] + bx; u16 z = v >> sh; t[0] |= (u8)(z >> 8); t[1] |= (u8)z; t[2] |= (u8)(v << (8 - sh)); } }
        px += w; }
    if (n > 80 - x0) n = 80 - x0; if (cx0 > x0 * 8) { x1 = cx0 >> 3; for (r = 0; r < h; r++) if (y + r >= cy0 && y + r < cy1) hw_mask(x1, y + r, tb[r] + (x1 - x0), n - (x1 - x0), c); return; }
    for (r = 0; r < h; r++) if (y + r >= cy0 && y + r < cy1) hw_mask(x0, y + r, tb[r], n, c); }

static const u8 BAY[16] = {0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5};
/* 絵の一行(抜き型と4枚)を、x の位置にずらして置く。and: 抜き型にかける4ドット周期の型 */
/* 前と同じ行をくり返すとき(縦2倍)は s を 0 に: 組み立てずに置くだけ */
static void srow(int x, int y, const u8 *s, int wb, int fl, int and4) {
    static const u8 *ls_; static u8 any; int sh = x & 7, xb = x >> 3, a, b, i, k, n = wb + (sh ? 1 : 0); if (y < cy0 || y >= cy1) return;
    a = cx0 >> 3; b = cx1 >> 3; a = a > xb ? a - xb : 0; b = b < xb + n ? b - xb : n; if (a >= b) return;
    if (!sh) { if (s) ls_ = s; hw_cut(xb + a, y, ls_ + a, wb, b - a, 1, fl, and4 << 4 | and4); return; }
    if (s) { const u8 *m = s; u8 *o = mb + a, l; ls_ = s; any = 0; { l = a ? m[a - 1] : 0; for (i = a; i < b; i++) { u8 c = i < wb ? m[i] : 0, v = (u8)(((u16)((u16)l << 8 | c)) >> sh); any |= *o++ = v; l = c; } }
        if (any && and4 != 15) { u8 t = (u8)(and4 << 4 | and4); t = (u8)(t >> (sh & 3) | t << (4 - (sh & 3))); for (i = a; i < b; i++) mb[i] &= t; }
        if (any && fl < 0) for (k = 0; k < 4; k++) { const u8 *p = s + wb * (k + 1); o = rb[k] + a; l = a ? p[a - 1] : 0; for (i = a; i < b; i++) { u8 c = i < wb ? p[i] : 0; *o++ = (u8)(((u16)((u16)l << 8 | c)) >> sh); l = c; } } }
    if (!any) return; if (fl >= 0) { hw_mask(xb + a, y, mb + a, b - a, fl); return; }
    hw_row(xb + a, y, mb + a, rb[0] + a, sizeof rb[0], b - a); }
static int bayer(int r, int t) { int k, v = 0; for (k = 0; k < 4; k++) if (BAY[(r & 3) * 4 + k] >= t) v |= 8 >> k; return v; }
static void cspr(const Op *o) { int w, h, r; const u8 *s = spr_get(o->a, &w, &h); int wb = w >> 3, st = wb * 5; if (!s) return;
#ifdef FAST_SPR
    if (h == o->h && w <= 32 && o->x >= cx0 && o->y >= cy0 && o->x + w + 8 <= cx1 && o->y + h <= cy1) { hw_spr(o->x >> 3, o->y, o->x & 7, s, wb, h, o->b); return; }
#endif
    if (!(o->x & 7)) {          /* そろっていれば、続いている行はまとめて置く。o->h は h より小さいことがある(つぶれた形) */
        int xb = o->x >> 3, a = MAX((cx0 >> 3) - xb, 0), b = MIN((cx1 >> 3) - xb, wb), e = MIN(o->h, cy1 - o->y), z, q; if (a >= b) return;
        for (r = MAX(cy0 - o->y, 0); r < e; r = q) { z = (int)((N)r * h / o->h); if (h == o->h) q = e; else for (q = r + 1; q < e && (int)((N)q * h / o->h) - z == q - r; q++) ; hw_cut(xb + a, o->y + r, s + z * st + a, wb, b - a, q - r, o->b, 255); } return; }
    if (h == o->h) { r = cy0 > o->y ? cy0 - o->y : 0; for (; r < h && o->y + r < cy1; r++) srow(o->x, o->y + r, s + r * st, wb, o->b, 15); } else for (r = 0; r < o->h; r++) srow(o->x, o->y + r, s + (r * h / o->h) * st, wb, o->b, 15); }
static void cmelt(const Op *o) { int w, h, r; const u8 *s = spr_get(o->a, &w, &h); int wb = w >> 3; if (s) for (r = 0; r < o->h; r++) srow(o->x, o->y + r, s + (r * h / o->h) * wb * 5, wb, -1, bayer(r, o->c)); }
static void cbig(const Op *o) {
    static u16 X2[256]; static u16 t_[5 * 22]; u8 *const t = (u8 *)t_; int w, h, r, i, l = -1; const u8 *s = spr_get(o->a, &w, &h); int wb = w >> 3; if (!s) return; if (!X2[1]) for (i = 0; i < 256; i++) { u16 v = 0; for (r = 0; r < 8; r++) if (i >> r & 1) v |= (u16)(3 << r * 2); { u8 *e = (u8 *)&X2[i]; e[0] = (u8)(v >> 8); e[1] = (u8)v; } }
    for (r = 0; r < o->h; r++) { int z = (int)((N)r * h / o->h); if (o->y + r < cy0 || o->y + r >= cy1) continue; if (z != l) { const u8 *q = s + z * wb * 5; u16 *d = (u16 *)t; for (i = wb * 5; i; i--) *d++ = X2[*q++]; } srow(o->x, o->y + r, z == l && !o->c ? 0 : t, wb * 2, o->b, o->c ? bayer(r, o->c) : 15); l = z; } }

extern void HWC unpic(const u8 *s, u8 *d, int wb);
#ifndef FAST_UNLZ
static u32 *tab; void unpic(const u8 *s, u8 *q, int wb) { u8 *q1 = q + wb, *q2 = q1 + wb, *q3 = q2 + wb; int i; for (i = 0; i < wb; i++, s += 4) { u32 v = tab[s[0]] | tab[256 + s[1]] | tab[512 + s[2]] | tab[768 + s[3]]; const u8 *e = (const u8 *)&v; *q++ = e[0]; *q1++ = e[1]; *q2++ = e[2]; *q3++ = e[3]; } }
#else
static u32 *tab; const u8 *unpic_tab;
#endif
/* 一枚絵: 2ドット1バイトの列をほどきながら4枚のプレーンに分け、背景の写しとして持つ。どの区画もここから写す */
static u8 *bd; static u32 bdn;
static int backdrop(int id) {
    const PicT *p = &PICT[id]; int hw = p->w >> 1, wb = p->w >> 3, y0, r, i, k; const u8 *z; u32 n = (u32)wb * 4 * p->h, at = p->off; u8 *buf; if (bdp == id) return 1; bdp = -1;
    if (bdn < n) { mem_free(bd); bdn = 0; if (!(bd = mem_get(n))) return 0; bdn = n; } if (!(tab = mem_get((u32)hw * 80 + 4112))) return 0; buf = (u8 *)(tab + 1024);
#ifdef FAST_UNLZ
    unpic_tab = (const u8 *)tab;
#endif
    z = pic_get(id);
    for (k = 0; k < 4; k++) for (i = 0; i < 256; i++) { u8 v[4]; int q; for (q = 0; q < 4; q++) v[q] = (u8)(((i >> 4 >> q & 1) << 1 | (i >> q & 1)) << (6 - 2 * k)); mcpy(&tab[k * 256 + i], v, 4); }
    for (y0 = 0; y0 < p->h; y0 += 80) {
        if (z) { unlz(z, buf); z = huge_at((u8 *)z, (u32)(z[0] | (u16)z[1] << 8) + 2); }
        else { u8 *t, *q; u32 m = p->off + p->len - at; if (m > 27000) m = 27000; if (!(q = art_read(at, m, &t))) { mem_free(tab); return 0; } unlz(q, buf); at += (u32)(q[0] | (u16)q[1] << 8) + 2; mem_free(t); }     /* 丸ごと置けない絵は、80行ずつ読んではほどく */
        for (r = 0; r < 80 && y0 + r < p->h; r++) unpic(buf + (unsigned)r * hw, huge_at(bd, (u32)(y0 + r) * (wb * 4)), wb); }
    mem_free(tab); picnow = -1; bdp = id; return 1; }
static void cpic(const Op *o) {
    int wb = PICT[o->a].w >> 3, a = cx0 >> 3, b = MIN(cx1 >> 3, wb), y, y1 = MIN(cy1, (int)PICT[o->a].h); if (a >= b) return; if (!backdrop(o->a)) { cfill(0, 0, PICT[o->a].w, PICT[o->a].h, 0, 0); return; }
    for (y = cy0; y < y1; y++) hw_row(a, y, 0, huge_at(bd, (u32)y * (wb * 4) + a), wb, b - a); }

/* 勲章: 形の表と色から48x48を組み立てる。同じものは使い回す */
static const u8 BAND[4][3] = {{2, 3, 3}, {7, 5, 14}, {4, 15, 2}, {4, 8, 7}};
#define NBC 22
static struct { Badge b; int grade, gl; u8 *px; u16 u; } bc[NBC];     /* px: 一行に 抜き型6・プレーン6x4 */
static const u8 *badge_px(const Badge *b, int grade, int gl) {
    static u8 row[48]; int i, j, k = 0, q; const u8 *sh = shapes + (b->shape & 7) * 1152, *m = BAND[grade & 3], *sp = 0; u8 *d; int c1 = b->c1, c2 = b->c2, w = 0, h = 0, wb = 0;
    for (i = 0; i < NBC; i++) { if (bc[i].px && bc[i].grade == grade && bc[i].gl == gl && bc[i].b.shape == b->shape && (!grade || (bc[i].b.c1 == b->c1 && bc[i].b.c2 == b->c2 && bc[i].b.spr == b->spr && bc[i].b.art == b->art))) { bc[i].u = clk; return bc[i].px; } if (bc[k].px && (!bc[i].px || (u16)(clk - bc[i].u) > (u16)(clk - bc[k].u))) k = i; }
    if (!bc[k].px && !(bc[k].px = mem_get(1440))) return 0; d = bc[k].px; bc[k].b = *b; bc[k].grade = grade; bc[k].gl = gl; bc[k].u = clk; if (grade && !b->art && b->spr >= 0) sp = spr_get(b->spr, &w, &h), wb = w >> 3;
    for (j = 0; j < 48; j++, d += 30) { for (i = 0; i < 48; i++) { int z = sh[j * 24 + (i >> 1)], s = i + j, c; z = i & 1 ? z & 15 : z >> 4; /* u+v = 2s-94 */
            switch (z) { case 0: row[i] = 16; continue; case 1: case 4: c = 0; break; case 2: c = m[s < 47 ? 0 : 1]; break; case 3: c = m[s < 47 ? 1 : 2]; break; default: c = !grade ? 3 : (s > 51 && !(s & 1)) || s > 67 ? c2 : c1; }
            if (grade && c && gl > -100) { q = s - gl; if (q > -3 && q < 3 && (i * 3 + j) & 3) c = 4; } row[i] = (u8)c; }
        if (grade && b->art) { if (j >= 12 && j < 36) for (i = 0; i < 24; i++) { int p = b->art[(j - 12) * 12 + (i >> 1)]; p = i & 1 ? p & 15 : p >> 4; if (p) row[12 + i] = (u8)p; } }
        else if (sp && j >= 24 - h / 2 && j < 24 - h / 2 + h) { const u8 *s = sp + (j - 24 + h / 2) * wb * 5; for (i = 0; i < w; i++) { u8 t = 128 >> (i & 7); int x = i >> 3; if (s[x] & t) row[24 - w / 2 + i] = (u8)((s[wb + x] & t ? 1 : 0) | (s[wb * 2 + x] & t ? 2 : 0) | (s[wb * 3 + x] & t ? 4 : 0) | (s[wb * 4 + x] & t ? 8 : 0)); } }
        mset(d, 0, 30); for (i = 0; i < 48; i++) if (row[i] < 16) { u8 t = 128 >> (i & 7), *e = d + (i >> 3); *e |= t; for (q = row[i]; q; q >>= 1) { e += 6; if (q & 1) *e |= t; } } }
    return bc[k].px; }
static void cbadge(const Op *o) {
    static u8 t[5 * 25]; int z = o->c, wb = 6 * z, j, i, k, q; const u8 *p = badge_px(o->p, o->a, o->b); if (!p) return;
    for (j = 0; j < 48; j++, p += 30) { int y = o->y + j * z; if (y + z <= cy0 || y >= cy1) continue; if (z == 1) { srow(o->x, y, p, 6, -1, 15); continue; } mset(t, 0, wb * 5); for (k = 0; k < 5; k++) for (i = 0; i < 48; i++) if (p[k * 6 + (i >> 3)] << (i & 7) & 128) for (q = 0; q < z; q++) { int x = i * z + q; t[k * wb + (x >> 3)] |= (u8)(128 >> (x & 7)); } for (q = 0; q < z; q++) srow(o->x, y + q, t, wb, -1, 15); } }

static void cmap(void) {
    int x, y, x0 = MAX(0, (cx0 - 8) / 24), y0 = MAX(0, (cy0 - 8) / 24), r;
    for (y = y0; y < 16 && 8 + y * 24 < cy1; y++) { int sy = 8 + y * 24, t = MAX(sy, cy0), n = MIN(sy + 24, cy1) - t, sx = 8 + x0 * 24; const Cell *c = &cur->map[y * 16 + x0]; if (n <= 0) continue; for (x = x0, r = -1; x < 16 && sx < cx1; x++, c++, sx += 24) { int e = c->edge;
        if (c->spr >= 254) { if (r < 0) { const Cell *q = c; for (r = x; r < 16 && q->spr >= 254; r++) q++; cfill(sx, sy, (r - x) * 24, 24, 0, 0); } if (x == r - 1) r = -1; if (c->spr == 255) continue;
            if (e) { if (e & 1) cfill(sx, sy, 24, 2, 14, 0); if (e & 2) cfill(sx, sy, 2, 24, 14, 0); if (e & 4) cfill(sx + 22, sy, 2, 24, 14, 0); if (e & 8) cfill(sx, sy, 2, 2, 14, 0); if (e & 16) cfill(sx + 22, sy, 2, 2, 14, 0); if (e & 32) cfill(sx, sy + 22, 2, 2, 14, 0); if (e & 64) cfill(sx + 22, sy + 22, 2, 2, 14, 0); if (c->dim) cfill(sx, sy, 24, 24, 0, 1); } }
        else { int a = MAX(sx, cx0) >> 3, b = MIN(sx + 24, cx1) >> 3; if (a < b) hw_blk(a, t, small + SMALL[c->spr].off + (t - sy) * 15 + 3 + (a - (sx >> 3)), 15, 3, b - a, n); if (c->dim) cfill(sx, sy, 24, 24, 0, 1); } } } }
static void draw(const Op *o) {
    switch (o->op) {
    case O_RECT: cfill(o->x, o->y, o->w, o->h, o->c, 0); break; case O_SHADE: cfill(o->x, o->y, o->w, o->h, o->c, 1); break; case O_FRAME: cframe(o->x, o->y, o->w, o->h, o->c); break;
    case O_WIN: { int x = o->x, y = o->y, w = o->w, h = o->h; cfill(x + 1, y + 1, w - 2, h - 2, 1, 0); cframe(x, y, w, h, 0); cframe(x + 1, y + 1, w - 2, h - 2, 4); cframe(x + 3, y + 3, w - 6, h - 6, 2); break; }
    case O_TEXT: ctext(o->x, o->y, o->p, o->c, 16); break; case O_T12: ctext(o->x, o->y, o->p, o->c, 12); break;
    case O_OUT: { int x = o->x + 1, y = o->y + 1; ctext(x - 1, y, o->p, 0, 16); ctext(x + 1, y, o->p, 0, 16); ctext(x, y - 1, o->p, 0, 16); ctext(x, y + 1, o->p, 0, 16); ctext(x + 1, y + 1, o->p, 0, 16); ctext(x, y, o->p, o->c, 16); break; }
    case O_PIC: cpic(o); break; case O_SPR: cspr(o); break; case O_BIG: cbig(o); break; case O_MELT: cmelt(o); break; case O_BADGE: cbadge(o); break; case O_MAP: cmap(); break; } }

/* ================================================================ 比べる */
static int same(const Op *a, const Op *b) {
#ifdef __WATCOMC__
    if (cmp7(a, b)) return 0;
#else
    if (a->op != b->op || a->c != b->c || a->x != b->x || a->y != b->y || a->w != b->w || a->h != b->h || a->a != b->a || a->b != b->b) return 0;
#endif
    if (a->op == O_TEXT || a->op == O_T12 || a->op == O_OUT) return !scmp(a->p, b->p);
    if (a->op == O_BADGE) { const Badge *x = a->p, *y = b->p; return x->shape == y->shape && x->c1 == y->c1 && x->c2 == y->c2 && x->spr == y->spr && x->art == y->art; } return 1; }
static void hurt(int x, int y, int w, int h) {
    int x1 = x + w, y1 = y + h, a, b, i; if (x < 0) x = 0; if (y < 0) y = 0; if (x1 > 640) x1 = 640; if (y1 > 400) y1 = 400; if (x >= x1 || y >= y1) return; a = x >> 4; b = ((x1 - 1) >> 4) - a + 1;
    for (y >>= 3, y1 = (y1 - 1) >> 3; y <= y1; y++) { u8 *d = dirty[y] + a; drow[y] = 1; for (i = b; i; i--) *d++ = 1; } }
static void hop(const Op *o) { hurt(o->x, o->y, o->w, o->h); }
static void diff(const List *a, const List *b) {   /* a: 前の並び b: 新しい並び */
    int i = 0, j = 0, k; const Op *x, *y;
    while (i < a->n && j < b->n) { x = &a->o[i]; y = &b->o[j];
        if (same(x, y)) { if (y->op == O_MAP) { const Cell *p = a->map, *q = b->map; for (k = 0; k < 256; k++, p++, q++) if (!(k & 15) && !mcmp(p, q, 16 * sizeof *p)) k += 15, p += 15, q += 15; else if (p->spr != q->spr || p->edge != q->edge || p->dim != q->dim) hurt(8 + (k & 15) * 24, 8 + (k >> 4) * 24, 24, 24); } i++; j++; continue; }
        for (k = 1; k < 14; k++) { if (j + k < b->n && same(x, &b->o[j + k])) { while (k--) hop(&b->o[j++]); break; } if (i + k < a->n && same(&a->o[i + k], y)) { while (k--) hop(&a->o[i++]); break; } }
        if (k == 14) hop(x), hop(y), i++, j++; }
    for (; i < a->n; i++) hop(&a->o[i]); for (; j < b->n; j++) hop(&b->o[j]); }
/* 見えているものと違うか(違う所はいらない) */
static int differs(const List *a, const List *b) { int i; if (a->n != b->n) return 1; for (i = b->n - 1; i >= 0; i--) if (!same(&a->o[i], &b->o[i]) || (b->o[i].op == O_MAP && mcmp(a->map, b->map, sizeof a->map))) return 1; return 0; }
static int covers(const Op *o) { int d = o->op == O_WIN ? 1 : 0; return (o->op == O_RECT || o->op == O_PIC || o->op == O_WIN || o->op == O_MAP) && o->x + d <= cx0 && o->y + d <= cy0 && o->x + o->w - d >= cx1 && o->y + o->h - d >= cy1; }
static void repaint(void) {
    static const Op *v[MAXOP]; int x, y, a, b, h, i, k, n = 0, x0 = 40, x1 = -1, y0 = 50, y1 = -1;
    for (y = 0; y < 50; y++) if (drow[y]) { const u8 *d = dirty[y]; if (y < y0) y0 = y; y1 = y; for (x = 0; x < x0; x++) if (d[x]) x0 = x; for (x = 39; x > x1; x--) if (d[x]) x1 = x; }
    if (y1 < 0) return; x0 *= 16; y0 *= 8; a = (x1 + 1) * 16; b = (y1 + 1) * 8; { const Op *o = cur->o; for (k = cur->n; k; k--, o++) if (o->x < a && o->y < b && o->x + o->w > x0 && o->y + o->h > y0) v[n++] = o; }        /* かかわりのない部品をふるい落とす */
    for (y = y0 >> 3; y <= y1; y++) if (drow[y]) for (x = 0; x < 40; x++) { u8 *d = dirty[y] + x; if (!*d) continue;
        a = x; for (b = x; b < 40 && *d; b++) d++; x = b; d -= b - a; mset(d, 0, b - a); for (h = y + 1; h < 50 && drow[h]; h++) { u8 *e = d + 40; for (i = b - a; i && *e; i--) e++; if (i) break; d += 40; mset(d, 0, b - a); }
        cx0 = a * 16; cx1 = b * 16; cy0 = y * 8; cy1 = h * 8; for (k = n - 1; k > 0; k--) if (covers(v[k])) break; if (k < 0) k = 0;
        for (; k < n; k++) { const Op *o = v[k]; if (o->x < cx1 && o->y < cy1 && o->x + o->w > cx0 && o->y + o->h > cy0) draw(o); } } }
#ifdef HOST
int g_full;
#endif
/* 並びができた。いま見せているものと同じなら色だけ。違えば、隠れているページへ前に描いた並びとの違いを描いて、見せる */
static u8 hold; void g_hold(int k) { hold = (u8)k; }
void g_end(int fade) {
    u16 q[16]; int i, ch = 0; List *o = ls[page ^ 1]; int k = fade > 0 ? 16 - MIN(fade, 12) * 4 / 3 : 16, hd = hold; hold = 0;
    if (hd < 2) { for (i = 0; i < 16; i++) { u16 c = pal[i]; if (k < 16) c = (u16)((c >> 8 & 15) * k / 16 << 8 | (c >> 4 & 15) * k / 16 << 4 | (c & 15) * k / 16); q[i] = c; if (c != shown[i]) ch = 1; } mcpy(shown, q, 32);
    if (hd || (o->any && !differs(o, cur))) { if (ch) hw_pal(q); return; } }
    o = ls[page]; mset(dirty, 0, sizeof dirty); mset(drow, 0, 50); if (o->any) diff(o, cur); else hurt(0, 0, 640, 400);
#ifdef HOST
    if (g_full) hurt(0, 0, 640, 400);
#endif
    hw_page(page); repaint(); cur->any = 1; ls[page] = cur; spare = o; if (hd) return; hw_show(page, q); page ^= 1; }

/* 起動ディスクが読めないときは、描いている途中でも、見えているページにじかに知らせを出して待つ */
static void dread(u16 s, int n, void *b) {
    static const char *const M[3] = {"プログラムディスクを読めません。", "起動したドライブに プログラムディスクを入れて、", "何かキーを押してください。"}; int t = 0, k, a0, a1, b0, b1;
    while (hw_disk(boot_drv, 0, s, n, b)) { if (++t < 3 || !f12) continue; t = 0; a0 = cx0; a1 = cx1; b0 = cy0; b1 = cy1; cx0 = 96; cx1 = 544; cy0 = 150; cy1 = 240; hw_page(page ^ 1); cfill(96, 150, 448, 90, 0, 0); cframe(100, 154, 440, 82, 4); for (k = 0; k < 3; k++) ctext(120, 166 + k * 20, M[k], k ? 4 : 8, 16);
        while (hw_keys()) ; while (!hw_keys()) ; while (hw_keys()) ; if (ls[page ^ 1]) ls[page ^ 1]->any = 0; hw_page(page); cx0 = a0; cx1 = a1; cy0 = b0; cy1 = b1; } }
