#include "ui.h"
u16 on, held; int song, slot, tmp, fade, lag = 4; u32 T; char tale[33]; Scene *go; u8 exact, lib_fixed;
static Scene *stack[12]; static int sn; static u16 last; static int rep[4];
int g_to(Scene *s) { go = s; return TO; } int g_push(Scene *s) { go = s; return PUSH; } int g_reset_to(Scene *s) { go = s; return RESET; }
static void drop(Scene *s) { if (s && s->fin) s->fin(s); }
void game_init(u32 s) { player_new("？", 0, 0, 1); rseed(s); T = 0; song = M_title; fade = 12; sn = 0; stack[sn++] = title_new(); }
void game_tick(u16 k) {
    int i, r; Scene *s; on = k & ~last & 0xF0; for (i = 0; i < 4; i++) if (k >> i & 1) { if (!rep[i] || (rep[i] >= 18 && rep[i] % 5 == 0)) on |= 1 << i; if (++rep[i] > 20000) rep[i] = 20; } else rep[i] = 0;
    held = k; last = k; T++; if (fade > 0) fade--; if (!sn) return; s = stack[--sn]; r = s->tick(s);
    switch (r) { case STAY: stack[sn++] = s; break; case POP: if (sn) drop(s); else stack[sn++] = s; break; case TO: if (!go->over) fade = 10; stack[sn++] = go; drop(s); break; case PUSH: if (!go->over) fade = 8; stack[sn++] = s; if (sn == LEN(stack)) drop(stack[--sn]); stack[sn++] = go; break; case RESET: while (sn) drop(stack[--sn]); stack[sn++] = go; fade = 12; if (s != go) drop(s); } }
static void draw_all(void) { int b = sn - 1; while (b > 0 && stack[b]->over) b--; for (; b >= 0 && b < sn; b++) stack[b]->draw(stack[b]); }
void game_draw(void) { g_begin(); draw_all(); g_end(fade); }
void game_save(void) { P.seed = seed; save_slot(slot); }
/* その場で答えを待つ窓(ディスクの入れかえなど)。いまの画面の上に出す。戻り値は選んだ番号 */
static const char *mo[2]; static void mrow(void *me, int k, Row *r) { (void)me; r->text = mo[k]; }
int modal(const char *q, const char *a, const char *b, int at) {
    static u8 busy; Line l[MAXL]; char *own = sdup(q); int i, n = b ? 2 : 1, ln, h, y; Cur c; u16 k, p = 0xFFFF; Scene *keepgo = go; if (busy || !own) return n - 1; busy = 1; mo[0] = a; mo[1] = b; c.i = at; c.top = 0; ln = wrap(own, 48, l); h = 40 + 20 * ln + RH * n; y = 180 - h / 2;
    for (;;) { u16 t0 = hw_ticks(); k = hw_keys(); on = k & ~p; p = k; T++; i = cur_step(&c, n, 2); if (i >= 0) { se(E_ok); break; } if (i == BACK) { c.i = n - 1; break; }
        g_begin(); draw_all(); d_win(110, y, 420, h); for (i = 0; i < ln; i++) d_text(128, y + 13 + 20 * i, lstr(&l[i]), i || ln == 1 ? 4 : 8); list(128, y + 24 + 20 * ln, 384, 2, n, mrow, 0, &c, 1); g_end(0); while (hw_ticks() == t0) ; }
    last = k; mset(rep, 0, sizeof rep); mem_free(own); busy = 0; go = keepgo; on = 0; return c.i; }

int cur_step(Cur *c, int n, int rows) {
    if (n > 0) { int o; if (c->i > n - 1) c->i = n - 1; o = c->i; if (ON(K_UP)) c->i = c->i ? c->i - 1 : n - 1; if (ON(K_DOWN)) c->i = (c->i + 1) % n; if (n > rows) { if (ON(K_LEFT)) c->i = MAX(c->i - rows, 0); if (ON(K_RIGHT)) c->i = MIN(c->i + rows, n - 1); } if (o != c->i) se(E_cursor); }
    if (c->top > c->i) c->top = c->i; if (c->i >= c->top + rows) c->top = c->i + 1 - rows; if (c->top > MAX(n - rows, 0)) c->top = MAX(n - rows, 0); if (ON(K_CANCEL)) { se(E_cancel); return BACK; } return ON(K_OK) && n > 0 ? c->i : NOPE; }
void list(int x, int y, int w, int rows, int n, RowFn f, void *me, const Cur *c, int act) {
    int k, top = MIN(c->top, MAX(n - rows, 0)), at = MIN(c->i, n - 1); for (k = top; k < n && k < top + rows; k++) { Row r; int yy = y + (k - top) * RH, tx = x + 5, col; r.text = r.right = ""; r.icon = -1; r.off = r.mark = 0; f(me, k, &r); if (k == at) { d_rect(x, yy, w, RH - 1, act ? 6 : 2); if (act && BLINK(16)) d_frame(x, yy, w, RH - 1, 8); }
        if (r.icon >= 0) d_spr(r.icon, tx, yy), tx += 19; col = r.off ? (k == at ? 1 : 2) : r.mark ? 8 : 4; if (tx + tw(r.text) + tw(r.right) > x + w - 6) d_text12(tx, yy + 2, r.text, col), d_text12(x + w - 5 - tw12(r.right), yy + 2, r.right, col); else d_text(tx, yy, r.text, col), d_textr(x + w - 5, yy, r.right, col); }
    if (n > rows) { int h = rows * RH, bh = MAX(h * rows / n, 8); d_rect(x + w + 1, y, 3, h, 0); d_rect(x + w + 1, y + (h - bh) * top / MAX(n - rows, 1), 3, bh, 8); } }

/* ---- 送りつきの文章窓 */
static int msg_tick(Scene *s) { Msg *m = (Msg *)s; m->t++; if (YES && m->t > 8) { se(E_cursor); m->i++; m->t = 0; if (m->i >= m->n) return m->then ? g_to(m->then) : POP; } return STAY; }
static void msg_draw(Scene *s) { Msg *m = (Msg *)s; Line l[MAXL]; int n, h, y, k; if (m->i >= m->n) return; n = wrap(m->pg[m->i], 48, l); h = 28 + 20 * n; y = 170 - h / 2; d_win(110, y, 420, h); for (k = 0; k < n; k++) d_text(128, y + 13 + 20 * k, lstr(&l[k]), !k && n > 1 && m->n == 1 ? 8 : 4); if (BLINK(20)) d_text(506, y + h - 20, "▼", 8); }
static void msg_fin(Scene *s) { Msg *m = (Msg *)s; while (m->n) mem_free(m->pg[--m->n]); mem_free(m); }
Msg *msg(void) { Msg *m = mem_get(sizeof(Msg)); mset(m, 0, sizeof *m); m->s.tick = msg_tick; m->s.draw = msg_draw; m->s.fin = msg_fin; m->s.over = 1; return m; }
Msg *msg_add(Msg *m, const char *s) { char *d; if (m->n < LEN(m->pg) && (d = sdup(s)) != 0) m->pg[m->n++] = d; return m; }
int say_one(const char *s) { return g_push(&msg_add(msg(), s)->s); }
int msg_push(Msg *m) { return g_push(&m->s); }
Msg *msg_news(void) { Msg *m = msg(); int i; for (i = 0; i < P.nnews; i++) if (m->n < LEN(m->pg)) m->pg[m->n++] = P.news[i]; else mem_free(P.news[i]); P.nnews = 0; return m; }

/* ---- 選択窓 */
typedef struct { Scene s; char *q; const char *o[2]; Cur c; Act_ act; } Ask;
static void ask_row(void *me, int k, Row *r) { r->text = ((Ask *)me)->o[k]; }
static int ask_tick(Scene *s) { Ask *a = (Ask *)s; int k = cur_step(&a->c, 2, 8); if (k == BACK) return POP; if (k < 0) return STAY; se(E_ok); return a->act(k); }
static void ask_draw(Scene *s) { Ask *a = (Ask *)s; Line l[MAXL]; int n = wrap(a->q, 36, l), h = 34 + 20 * n + RH * 2, y = 170 - h / 2, k; d_win(50, y, 320, h); for (k = 0; k < n; k++) d_text(66, y + 12 + 20 * k, lstr(&l[k]), 4); list(66, y + 20 + 20 * n, 288, 8, 2, ask_row, a, &a->c, 1); }
static void ask_fin(Scene *s) { mem_free(((Ask *)s)->q); mem_free(s); }
int ask(const char *q, const char *x, const char *y, Act_ f) { Ask *a = mem_get(sizeof(Ask)); mset(a, 0, sizeof *a); a->s.tick = ask_tick; a->s.draw = ask_draw; a->s.fin = ask_fin; a->s.over = 1; a->q = sdup(q); a->o[0] = x; a->o[1] = y; a->act = f; return g_push(&a->s); }

/* ---- 下の画面を出してから、その上に重ねる */
typedef struct { Scene s; Scene *a; Msg *b; } Two;
static int two_tick(Scene *s) { Two *t = (Two *)s; Scene *a; if (t->b) { if (t->b->s.tick(&t->b->s) == POP) msg_fin(&t->b->s), t->b = 0; return STAY; } a = t->a; t->a = 0; return a ? g_reset_to(a) : POP; }
static void two_draw(Scene *s) { Two *t = (Two *)s; if (t->a) t->a->draw(t->a); if (t->b) msg_draw(&t->b->s); }
static void two_fin(Scene *s) { Two *t = (Two *)s; if (t->b) msg_fin(&t->b->s); mem_free(t); }
Scene *two(Scene *a, Msg *b) { Two *t = mem_get(sizeof(Two)); mset(t, 0, sizeof *t); t->s.tick = two_tick; t->s.draw = two_draw; t->s.fin = two_fin; t->a = a; t->b = b; return &t->s; }

void status_panel(int x, int y) {
    const Derived *d = derived(); N mh = d->maxhp, mm = d->maxmp; d_text(x, y, P.name, 4); d_textr(x + 212, y, fm("Lv%ld %s級", P.lv, RANK[P.rank]), 8);
    d_text12(x, y + 22, "HP", 4); d_bar(x + 18, y + 23, 100, 10, P.hp, mh, P.hp * 4 < mh ? 6 : 8); d_textr(x + 212, y + 19, fm("%ld/%ld", MAX(P.hp, 0), mh), 4); d_text12(x, y + 40, "MP", 4); d_bar(x + 18, y + 41, 100, 10, P.mp, mm, 4); d_textr(x + 212, y + 37, fm("%ld/%ld", P.mp, mm), 4); }
Scene *home(void) { come_home(); diving = 0; return town_new(0); }
int titles_pages(Msg *m) { int v[N_TITLES], n = check_titles(v), i; if (n) se(E_quest); for (i = 0; i < n; i++) { const S3 *t = &TITLE[v[i]]; msg_add(m, fm("称号「%s」を手に入れた！\n%s　効果：%s", t->a, t->b, t->c)); } return n; }
