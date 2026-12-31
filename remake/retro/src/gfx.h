/* 描画。ゲームは毎回すべての描画命令を並べ、前に同じページへ描いたときの並びと比べて、違う所だけを描き直す */
#ifndef GFX_H
#define GFX_H
#include "sys.h"
typedef struct { u8 shape, c1, c2; int spr; const u8 *art; } Badge;
void g_hold(int k);    /* このコマは見せない。1: 描かずに色だけ変える 2: 隠れているページに描いておく */
void g_begin(void); void g_end(int fade); void g_reset(void);
void d_master(void); void d_env(const u16 *e); void d_picpal(int pic); void d_tint(int c);     /* 全体を色 c に寄せる。絵は描き直さないので、いつでも速い */
void d_clear(int c); void d_rect(int x, int y, int w, int h, int c); void d_shade(int x, int y, int w, int h, int c); void d_frame(int x, int y, int w, int h, int c);
void d_win(int x, int y, int w, int h); void d_title(int x, int y, const char *s); void d_bar(int x, int y, int w, int h, N v, N m, int c);
int d_text(int x, int y, const char *s, int c); int d_text12(int x, int y, const char *s, int c); void d_texto(int x, int y, const char *s, int c); void d_textr(int x, int y, const char *s, int c); void d_textc(int x, int y, const char *s, int c);
int d_para(int x, int y, int cols, const char *s, int c); int d_para12(int x, int y, int cols, const char *s, int c);
void d_pic(int pic); void d_spr(int id, int x, int y); void d_sprx(int id, int x, int y, int flash, int squash); void d_big(int id, int x, int y, int flash, int squash, int melt); void d_melt(int id, int x, int y, int t);
void d_badge(int x, int y, int z, const Badge *b, int grade, int glint);
typedef struct { u8 spr, edge, dim; } EVEN Cell;     /* spr: 絵の番号 / 254 岩 / 255 なにもない  edge: 上左右 左上右上左下右下 */
void d_map(const Cell *c);                      /* 16x16 マス、(8,8) から */
void art_init(void); void art_need(int spr);
int spr_id(const char *name);
#endif
