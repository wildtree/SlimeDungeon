/* 16ビット機版の共通部分: 型・文字列・メモリ・乱数・読み書き・機械の層への口
   int は 16ビット(PC-98)のことも 32ビットのこともある。ゲームの数値は N (32ビット以上) で持ち、
   int は座標・番号・小さな数だけに使う。fm() の %d は int、%ld は N。 */
#ifndef SYS_H
#define SYS_H
#ifdef __mc68000__
#define EVEN __attribute__((aligned(2)))      /* 68000 は奇数番地の2・4バイトを読めない */
#else
#define EVEN
#endif
typedef unsigned char u8; typedef signed char i8; typedef unsigned short u16; typedef short i16;
#ifdef HOST
typedef unsigned int u32;
#define FMT(a, b) __attribute__((format(printf, a, b)))
#else
typedef unsigned long u32;
#define FMT(a, b)
#endif
typedef long N;
#include "data.h"
#define MIN(a, b) ((a) < (b) ? (a) : (b))
#define MAX(a, b) ((a) > (b) ? (a) : (b))
#define LEN(a) ((int)(sizeof(a) / sizeof((a)[0])))
N nclamp(N v, N a, N b);

/* ---- 文字列(シフトJIS)。fm の結果は輪になった置き場にあり、しばらくのあいだだけ有効 */
char *fm(const char *f, ...) FMT(1, 2);
char *keep(int n);                      /* 同じ置き場から n バイト */
int slen(const char *s); int scmp(const char *a, const char *b); void scpy(char *d, const char *s, int cap); int sbegin(const char *s, const char *p); const char *sfind(const char *s, const char *p);
char *srep(const char *s, const char *a, const char *b);        /* 置きかえ */
char *scut(const char *s, int chars);   /* はじめの chars 文字 */
char *join(const char *a, const char *b);
#define LEAD(c) (((u8)(c) >= 0x81 && (u8)(c) <= 0x9F) || (u8)(c) >= 0xE0)
int tw(const char *s); int tw12(const char *s);
/* 半角 cols 文字で折り返す。行は s の中を指す(始まりと長さ)。戻り値は行の数 */
#define MAXL 26
typedef struct { const char *s; int n; } Line;
int wrap(const char *s, int cols, Line *l); char *lstr(const Line *l);  /* 行の頭の空白は取る */

/* ---- メモリ。足りないときは絵の写しから捨てる */
void mcpy(void *d, const void *s, unsigned n); void mset(void *d, int c, unsigned n); int mcmp(const void *a, const void *b, unsigned n);
#ifdef __WATCOMC__
#pragma aux mcpy = "push ds" "mov ds,dx" "shr cx,1" "rep movsw" "adc cx,cx" "rep movsb" "pop ds" parm [es di] [dx si] [cx] modify exact [cx si di];
#pragma aux mset = "mov ah,al" "shr cx,1" "rep stosw" "adc cx,cx" "rep stosb" parm [es di] [ax] [cx] modify exact [ax cx di];
int cmp7(const void *a, const void *b);
#pragma aux cmp7 = "push ds" "mov ds,dx" "mov cx,7" "xor ax,ax" "repe cmpsw" "je L1" "inc ax" "L1: pop ds" parm [es di] [dx si] value [ax] modify exact [ax cx si di];
#pragma aux mcmp = "push ds" "mov ds,dx" "xor ax,ax" "repe cmpsb" "je L1" "inc ax" "L1: pop ds" parm [es di] [dx si] [cx] value [ax] modify exact [ax cx si di];
#endif

void *mem_get(u32 n); void mem_free(void *p); char *sdup(const char *s); u32 mem_left(void);
void mem_init(void); void mem_add(void *p, u32 n);
extern int (*mem_need)(void);           /* 一つ捨てられたら1 */

/* ---- 乱数(xorshift32)。Rust 版と同じ列 */
extern u32 seed; u32 rnext(void); void rseed(u32 s); N below(N n); N range(N a, N b); int pct(N p); int weighted(const N *w, int n);

/* ---- 数の読み書き(下の桁から) */
typedef struct { const u8 *p, *e; u8 bad; } Rd;
u8 r8(Rd *r); u16 r16(Rd *r); u32 r32(Rd *r); N ri(Rd *r);
u32 fsum(u32 h, const u8 *p, unsigned n);
#define SUM0 0x811C9DC5UL

/* ---- 機械の層(98/ x68k/ host/) */
enum { K_UP = 1, K_DOWN = 2, K_LEFT = 4, K_RIGHT = 8, K_OK = 16, K_CANCEL = 32, K_MENU = 64, K_SUB = 128 };
#ifdef __WATCOMC__
#define HWC __cdecl far
#else
#define HWC
#endif
u16 hw_keys(void); u16 hw_ticks(void);  /* 画面の書きかえの回数(約56Hz)。あふれて0にもどる */
u8 *hw_page(int p);                     /* 描く側のページ */
void hw_show(int p, const u16 *pal);    /* 見せるページと色。書きかえの合間に */
void hw_pal(const u16 *pal);
void HWC hw_mask(int xb, int y, const u8 *m, int n, int c);         /* m の立っている点を色 c に。xb は8ドット単位 */
void HWC hw_row(int xb, int y, const u8 *m, const u8 *p, int st, int n);  /* 4枚のプレーン p, p+st, .. を。m が 0 なら抜きなし */
void HWC hw_spr(int xb, int y, int sh, const u8 *s, int wb, int h, int fl);   /* 小さな絵(抜き型と4枚)を sh ドットずらして置く。fl が 0 以上ならその色で塗りつぶす。FAST_SPR のときだけ使う */
void HWC hw_cut(int xb, int y, const u8 *s, int wb, int n, int h, int fl, int and8);   /* 8ドットにそろった絵(抜き型と4枚が wb ずつ並んだ行)から、横 n バイト縦 h 行。fl は hw_spr と同じ。and8: 抜き型にかける型 */
void HWC hw_blk(int xb, int y, const u8 *p, int st, int ps, int n, int h);   /* すきまのない絵。p: 1枚目のプレーン(次は ps 先)、行は st おき。横 n バイト、縦 h */
void HWC hw_fill(int x0, int y0, int x1, int y1, int c, int pat);   /* pat 1: (x+y) が偶数の点だけ */
void hw_kanji(u16 c, u8 *o); void hw_ank(int c, u8 *o);         /* 16x16 / 8x16 */
int hw_disk(int drv, int wr, u16 sec, int n, void *b);          /* 1024バイトの区画。0:よい 1:だめ 2:書きこみ禁止 */
int hw_ready(int drv);                  /* ディスクが入れかわったかもしれなければ 1、なければ 0 */
void hw_song(int n); void hw_se(int n); void hw_vol(int b, int s);
extern int boot_drv, drives; extern u16 prog_sec;       /* 起動したドライブ、台数、art.bin の先頭の区画 */
#endif
