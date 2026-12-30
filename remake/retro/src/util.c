#include <stdarg.h>
#include "sys.h"
N nclamp(N v, N a, N b) { return v < a ? a : v > b ? b : v; }
#ifndef __WATCOMC__
#ifndef FAST_MEM
void mcpy(void *d, const void *s, unsigned n) { u8 *a = d; const u8 *b = s; while (n--) *a++ = *b++; }
void mset(void *d, int c, unsigned n) { u8 *a = d; while (n--) *a++ = (u8)c; }
#endif
int mcmp(const void *a, const void *b, unsigned n) { const u8 *x = a, *y = b; while (n--) if (*x++ != *y++) return 1; return 0; }
#endif
int slen(const char *s) { int n = 0; while (*s++) n++; return n; }
int scmp(const char *a, const char *b) { while (*a && *a == *b) a++, b++; return (u8)*a - (u8)*b; }
void scpy(char *d, const char *s, int cap) {   /* 二バイトの字の途中では切らない */
    while (*s) { int k = LEAD(*s) ? 2 : 1; if (cap <= k) break; *d++ = *s++; if (k == 2) *d++ = *s++; cap -= k; } *d = 0; }
int sbegin(const char *s, const char *p) { while (*p) if (*s++ != *p++) return 0; return 1; }
const char *sfind(const char *s, const char *p) { while (*s) { if (sbegin(s, p)) return s; s += LEAD(*s) ? 2 : 1; } return 0; }

#define RING 8192
static char ring[RING]; static int rp;
char *keep(int n) { char *p; if (rp + n > RING) rp = 0; p = ring + rp; rp += n; return p; }
char *join(const char *a, const char *b) { int n = slen(a), m = slen(b); char *o = keep(n + m + 1); mcpy(o, a, n); mcpy(o + n, b, m + 1); return o; }
char *srep(const char *s, const char *a, const char *b) {
    int la = slen(a), lb = slen(b), n = 1; const char *q; char *o, *w; for (q = s; *q;) if (sbegin(q, a)) n += lb, q += la; else { int k = LEAD(*q) ? 2 : 1; n += k; q += k; }
    o = w = keep(n); while (*s) if (sbegin(s, a)) mcpy(w, b, lb), w += lb, s += la; else { if (LEAD(*s)) *w++ = *s++; *w++ = *s++; } *w = 0; return o; }
char *scut(const char *s, int k) { const char *q = s; char *o; int n; while (k-- > 0 && *q) q += LEAD(*q) ? 2 : 1; n = (int)(q - s); o = keep(n + 1); mcpy(o, s, n); o[n] = 0; return o; }
static int numz(char *b, N v) {    /* 後ろから。戻り値はけた数 */
    int n = 0, neg = v < 0; u32 u = neg ? (u32)-v : (u32)v; while (u > 65535UL) { b[n++] = (char)('0' + (int)(u % 10)); u /= 10; } { unsigned w = (unsigned)u; do { b[n++] = (char)('0' + w % 10); w /= 10; } while (w); } if (neg) b[n++] = '-'; return n; }
char *fm(const char *f, ...) {
    va_list a; const char *q; int n = 1; char b[14], *o, *w; va_start(a, f);
    for (q = f; *q; q++) if (*q != '%') { n++; if (LEAD(*q)) q++, n++; } else { q++; if (*q == 's') n += slen(va_arg(a, const char *)); else if (*q == 'l') { q++; (void)va_arg(a, N); n += 11; } else if (*q == 'd') { (void)va_arg(a, int); n += 11; } else n++; }
    va_end(a); o = w = keep(n); va_start(a, f);
    for (q = f; *q; q++) { if (*q != '%') { if (LEAD(*q)) *w++ = *q++; *w++ = *q; continue; } q++;
        if (*q == 's') { const char *s = va_arg(a, const char *); while (*s) *w++ = *s++; } else if (*q == '%') *w++ = '%'; else { N v; int k; if (*q == 'l') q++, v = va_arg(a, N); else v = va_arg(a, int); k = numz(b, v); while (k) *w++ = b[--k]; } }
    *w = 0; va_end(a); return o; }
int tw(const char *s) { return slen(s) * 8; }
int tw12(const char *s) { return slen(s) * 6; }
static int nohead(const char *s) {      /* 行の頭に置かない字 */
    static const char K[] = "。、！？」…ーっ"; int i; if (*s == ')' || *s == '%') return 1; if (!LEAD(*s)) return 0; for (i = 0; K[i]; i += 2) if (K[i] == s[0] && K[i + 1] == s[1]) return 1; return 0; }
int wrap(const char *s, int cols, Line *l) {
    int n = 0, c = 0; const char *b = s;
    while (*s && n < MAXL - 1) { int k = LEAD(*s) ? 2 : 1;
        if (*s == '\n') { l[n].s = b; l[n++].n = (int)(s - b); b = ++s; c = 0; continue; }
        if (c + k > cols && !nohead(s)) { l[n].s = b; l[n++].n = (int)(s - b); b = s; c = 0; if (*s == ' ') { b = ++s; continue; } }
        s += k; c += k; }
    if (s > b) { l[n].s = b; l[n++].n = (int)(s - b); } return n; }
char *lstr(const Line *l) { const char *s = l->s; int n = l->n; char *o; for (;;) if (n && *s == ' ') s++, n--; else if (n > 1 && (u8)s[0] == 0x81 && (u8)s[1] == 0x40) s += 2, n -= 2; else break; o = keep(n + 1); mcpy(o, s, n); o[n] = 0; return o; }

/* ---- 乱数。32ビットのずらしは8086には重いので、16ビットずつ */
u32 seed = 0x12345678UL;
void rseed(u32 s) { seed = s ? s : 0x12345678UL; }
u32 rnext(void) { u16 h = (u16)(seed >> 16), l = (u16)seed; h ^= (u16)((u16)(h << 13) | l >> 3); l ^= (u16)(l << 13); l ^= h >> 1; h ^= (u16)((u16)(h << 5) | l >> 11); l ^= (u16)(l << 5); return seed = (u32)h << 16 | l; }
N below(N n) { if (n <= 0) return 0; return (N)((rnext() >> 8) % (u32)n); }
N range(N a, N b) { return a + below(b - a + 1); }
int pct(N p) { return below(100) < p; }
int weighted(const N *w, int n) { N s = 0, r; int i; for (i = 0; i < n; i++) s += w[i]; r = below(s); for (i = 0; i < n; i++) { if (r < w[i]) return i; r -= w[i]; } return 0; }

u8 r8(Rd *r) { if (r->p >= r->e) { r->bad = 1; return 0; } return *r->p++; }
u16 r16(Rd *r) { u16 a = r8(r); return (u16)(a | (u16)r8(r) << 8); }
u32 r32(Rd *r) { u32 a = r16(r); return a | (u32)r16(r) << 16; }
N ri(Rd *r) { u32 v = r32(r); return v & 0x80000000UL ? -(N)((~v & 0xFFFFFFFFUL) + 1) : (N)v; }
u32 fsum(u32 h, const u8 *p, unsigned n) {      /* FNV-1a。0x01000193 倍 = (h<<24) + h*0x193 */
    while (n--) { u16 lo, hi; u32 a; h ^= *p++; lo = (u16)h; hi = (u16)(h >> 16); a = (u32)lo * 0x193; h = a + ((u32)(u16)(hi * 0x193u + (lo << 8)) << 16); h &= 0xFFFFFFFFUL; } return h; }

/* ---- メモリ。16バイト単位のかたまりを一列につなぐ(PC-98 では区切りをまたぐので、番地は段落で数える) */
#ifdef __WATCOMC__
#include <i86.h>
typedef u16 At; 
#define HD(a) ((Hd *)MK_FP(a, 0))
#define ATP(p) (FP_SEG(p) + (FP_OFF(p) >> 4))
#else
typedef unsigned long At;
#define HD(a) ((Hd *)((a) << 4))
#define ATP(p) ((At)(p) >> 4)
#endif
typedef struct { At n, next; u8 used; } Hd;     /* n: 頭をふくむ段落の数 */
#define HP (sizeof(Hd) > 16 ? 2 : 1)
static At head; int (*mem_need)(void);
void mem_init(void) { head = 0; }
void mem_add(void *p, u32 n) { At a = ATP((char *)p + 15), *q = &head, e = (At)(n >> 4) - 1; Hd *h; while (*q && *q < a) q = &HD(*q)->next; h = HD(a); h->n = e; h->next = *q; h->used = 0; *q = a; }
void *mem_get(u32 n) {
    At k = (At)((n + 15) >> 4) + HP, a, best; Hd *h;
    for (;;) { best = 0; for (a = head; a; a = h->next) { h = HD(a); if (!h->used) { while (h->next && h->next == a + h->n && !HD(h->next)->used) { Hd *x = HD(h->next); h->n += x->n; h->next = x->next; } if (h->n >= k && (!best || h->n < HD(best)->n)) best = a; } } if (best || !mem_need || !mem_need()) break; }
    if (!best) return 0; h = HD(best); if (h->n - k > 2) { Hd *x = HD(best + k); x->n = h->n - k; x->next = h->next; x->used = 0; h->n = k; h->next = best + k; } h->used = 1; return HD(best + HP); }
void mem_free(void *p) { if (p) HD(ATP(p) - HP)->used = 0; }
u32 mem_left(void) { u32 s = 0; At a; for (a = head; a; a = HD(a)->next) if (!HD(a)->used) s += (u32)HD(a)->n << 4; return s; }
char *sdup(const char *s) { int n = slen(s) + 1; char *d = mem_get(n); if (d) mcpy(d, s, n); return d; }
