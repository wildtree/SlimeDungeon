/* 画面(シーン)の積み重ねと共通部品。Rust 版の ui/mod.rs */
#ifndef UI_H
#define UI_H
#include "game.h"
typedef struct Scene Scene; struct Scene { int (*tick)(Scene *); void (*draw)(Scene *); void (*fin)(Scene *); u8 over; };
enum { STAY, POP, TO, PUSH, RESET }; extern Scene *go;
int g_to(Scene *s); int g_push(Scene *s); int g_reset_to(Scene *s);
extern u16 on, held; extern int song, slot, tmp, fade; extern u32 T; extern char tale[33]; extern int lag; /* 描くのが遅れたとき、一度に進めてよいコマ数。場面が毎コマ決める */ extern u8 exact, lib_fixed; /* exact: Rust 版と同じ光り方(比べるとき) */
#define ON(k) (on & (k))
#define YES (on & (K_OK | K_CANCEL))
#define BLINK(n) (T / (n) % 2 == 0)
#define se(x) hw_se(x)
void game_init(u32 s); void game_tick(u16 k); void game_draw(void); void game_save(void); int modal(const char *msg, const char *a, const char *b, int at);     /* 取消は b。at は初めに指しているもの */
typedef struct { int i, top; } Cur; enum { NOPE = -1, BACK = -2 }; int cur_step(Cur *c, int n, int rows);
typedef struct { const char *text, *right; int icon; u8 off, mark; } Row; typedef void (*RowFn)(void *me, int k, Row *r);
#define RH 18
void list(int x, int y, int w, int rows, int n, RowFn f, void *me, const Cur *c, int active);
typedef struct { Scene s; char *pg[26]; int n, i, t; Scene *then; } Msg; Msg *msg(void); Msg *msg_add(Msg *m, const char *s); int say_one(const char *s); int msg_push(Msg *m); Msg *msg_news(void);
typedef int (*Act_)(int k); int ask(const char *q, const char *a, const char *b, Act_ f);
void status_panel(int x, int y); Scene *home(void); int titles_pages(Msg *m); Scene *two(Scene *a, Msg *b);
Scene *title_new(void); Scene *town_new(int place); Scene *field_new(void); Scene *fight_new(int idx); Scene *menu_new(void); Scene *opt_new(void); Scene *level_new(void); Scene *rip_new(void); Scene *ending_new(int last); Scene *board_new(void); Scene *story_new(int guild); Scene *shelf_new(void);
int ko(void); void equip(int bag); int cores_n(void); int cores_at(int i, int *k, int *l); char *gear_line(const Gear *g); int waiting(void); void shelf_draw(int x, int y, int cols, int rows, int top, int sel); int read_scn_disk(void); void heads_scan(void); void heads_poll(void); int owned(int k); int nowned(void); int icon_of(int kind); char *part(const char *t, int k); extern u8 user_in;
#define SL(n) (T / (exact ? (n) : (n) * 6))        /* 飾りの動き。遅い機械ではゆっくりに */
#endif
