/* シナリオの画面: 掲示板・進み具合・授与式・勲章の飾り棚 */
#include "ui.h"
static char *starstr(int n) { return scut("★★★★★☆☆☆☆☆" + (5 - MIN(n, 5)) * 2, 5); }
static int glint(int k, int z) { u32 t = T + (u32)k * 34; if (exact) return (int)(t / 2 % 190) - 40; return (int)(t / (z > 1 ? 16 : 8) * (z > 1 ? 8 : 4) % 190) - 40; }
static void glitter(int x, int y, int w, int h, int n) { int k; u32 t = exact ? T : T / 12 * 12; if (!exact) n = n / 2 + 1; for (k = 0; k < n; k++) { int a = (int)((t / 3 + k * 23) % 60), l, px, py; N s; if (a > 8) continue; s = (N)(t / 180 + k) * 37; px = x + (int)((s * 53 + k * 91) % w); py = y + (int)((s * 29 + k * 47) % h); l = a < 3 || a > 6 ? 1 : 3; d_rect(px - l, py, l * 2 + 1, 1, 4); d_rect(px, py - l, 1, l * 2 + 1, 4); d_rect(px, py, 1, 1, 8); } }

/* ---- 掲示板 */
static struct { Scene s; Cur c; int pick; u8 can[LEN(lib)]; } Bo;
static void bo_check(void) { int i; for (i = 0; i < nlib; i++) { Scn *s = lib_scn(i); Bo.can[i] = (u8)(s && can_start(s)); } }
#define EXTRA (!lib_fixed)
static int start_act(int a) { Msg *m; int i; Run *r; if (a != 1) return POP; if (!scn_start(Bo.pick)) return POP; r = P.run; se(E_rank); game_save(); m = msg(); for (i = 0; i < r->s.intro.n; i++) msg_add(m, r->s.intro.v[i]); m->then = story_new(1); return g_to(&m->s); }
static int bo_tick(Scene *s) { int k; Scn *q; (void)s; song = M_town; k = cur_step(&Bo.c, nlib + EXTRA, 15); if (k == BACK) return POP; if (k < 0) return STAY;
    if (k >= nlib) { se(E_ok); if (read_scn_disk() > 0) { Bo.c.i = Bo.c.top = 0; bo_check(); se(E_quest); } return STAY; }
    if (!(q = lib_scn(k))) return STAY; if (P.run) { se(E_no); return say_one("いま挑んでいるシナリオがあります。挑めるのは、一度に一つです。"); }
    if (!Bo.can[k]) { int g = guild_lv(q->stars); se(E_no); return say_one(P.rank < MIN_RANK ? "シナリオに挑めるのは、C級になってからです。" : P.town[GUILD] < g ? fm("これに挑めるのは、ギルドがLv%dからです。\nギルドを支援してみましょう。", g) : "まだ発動の条件を満たしていません。"); }
    se(E_ok); Bo.pick = k; return ask(fm("「%s」に挑みますか？\n推奨は%s級です。%s", q->title, RANK[q->rec], P.rank < q->rec ? "いまの級では手ごわいでしょう。" : ""), "まだ やめておく", "挑む", start_act); }
static void bo_row(void *me, int k, Row *r) { const Medal *m; (void)me; if (k >= nlib) { r->text = "シナリオディスクを読む"; r->icon = S_tool; return; } r->text = lib[k].title; r->off = !Bo.can[k]; if (P.run && !scmp(P.run->s.id, lib[k].id)) r->mark = 1, r->right = "挑戦中"; else if ((m = medal(lib[k].id)) != 0) r->right = fm("%s章", GRADE[m->grade]); else if (Bo.can[k]) r->right = "NEW"; }
static int bo_y, bo_n, bo_room, bo_rest, bo_restok; /* bo_room が 0 なら数えるだけ。それをこえた行は「ほか◯件」にまとめる */
static void row12(const char *s, int ok) { d_text12(292, bo_y, ok ? "済" : "未", ok ? 10 : 6); d_text12(314, bo_y, s, ok ? 4 : 2); bo_y += 15; }
/* w: 件数に数えるか、all: その条件ぜんたいが済んだか */
static int need_row(int w, int all) { if (++bo_n <= bo_room) return 1; bo_rest += w; bo_restok &= !!all; return 0; }
static const char *ctext_(const Scn *s, const Cond *c) { const char *t; int n, k; if (c->kind == C_ENDING && !met(0, c)) t = fm("「%s」で、ある結末を見る", part(c->t, 1)); else t = cond_text(s, c); if (slen(t) <= 48) return t; for (n = k = 0; t[n]; k++) { int w = LEAD(t[n]) ? 2 : 1; if (n + w > 46) break; n += w; } return join(scut(t, k), "…"); }
static void bo_needs(const Scn *s, int room) {
    int i, j, k, gl = guild_lv(s->stars), all; bo_n = bo_rest = 0; bo_restok = 1; bo_room = room; k = P.rank >= MIN_RANK; if (need_row(1, k)) row12(fm("%s級以上", RANK[MIN_RANK]), k); k = P.town[GUILD] >= gl; if (need_row(1, k)) row12(fm("ギルドのLv%d以上(いま Lv%d)", gl, (int)P.town[GUILD]), k);
    for (i = 0; i < s->needs.n; i++) { const Need *c = &s->needs.v[i]; if (c->c == 1 && ((c->of[0].kind == C_RANK && c->of[0].a <= MIN_RANK) || (c->of[0].kind == C_TOWN && c->of[0].a == GUILD && c->of[0].b <= gl))) continue; all = need(0, c); if (c->n != c->c && need_row(0, all)) row12(fm("次のうち%dつ", c->n), all); for (j = 0; j < c->c; j++) if (need_row(1, all)) row12(c->n != c->c ? fm("  %s", ctext_(s, &c->of[j])) : ctext_(s, &c->of[j]), met(0, &c->of[j])); } }
static void bo_draw(Scene *sc) {
    const Scn *s; const Step *q; const Medal *m; int x = 290, y, i; (void)sc; d_master(); d_clear(0); d_shade(0, 0, 640, 400, 5); d_win(4, 4, 266, 392); d_title(16, 6, "シナリオの掲示板"); list(12, 32, 246, 15, nlib + EXTRA, bo_row, 0, &Bo.c, 1); if (scn_bad) d_para12(16, 318, 40, scn_bad, 6);
    d_win(274, 4, 362, 392); if (!(s = lib_scn(Bo.c.i))) { if (Bo.c.i >= nlib) d_para(x, 24, 41, "シナリオディスクに入っているシナリオを、この掲示板に貼り出します。\n\nユーザディスクのかわりにシナリオディスクを入れて、えらんでください。追加のディスクも、同じように読めます。\n\n記録のときには、ユーザディスクにもどします(知らせが出ます)。", 4); return; }
    m = medal(s->id); d_badge(572, 16, 1, &s->badge, m ? m->grade : 0, m ? glint(0, 1) : -200); d_text(x, 18, s->title, 8); d_text12(x, 40, fm("作者 %s  版%d", s->author, (int)s->ver), 2); d_text(x, 58, fm("難易度 %s", starstr(s->stars)), 4); d_text(x, 78, fm("推奨ランク %s級   目安 %ld日", RANK[s->rec], s->par), P.rank < s->rec ? 6 : 4);
    d_rect(x, 100, 330, 1, 2); d_title(x, 106, "ゴール"); q = &s->steps[s->goal]; d_text(x + 72, 107, q->name, 8); y = d_para(x, 130, 41, step_goal(q), 4); y += 2;
    /* 条件が入りきらないときは、まずゴールの文を2行までにし、それでも余れば「ほか◯件」にまとめる */
    { Line l[MAXL]; int n = wrap(q->text, 54, l), cut = 0, room = MAX((300 - y - n * 14) / 15, 1), all; bo_needs(s, 0); all = bo_n; if (all > room && n > 2) n = 2, cut = 1, room = MAX((300 - y - n * 14) / 15, 1);
        for (i = 0; i < n; i++, y += 14) d_text12(x, y, cut && i == 1 ? join(lstr(&l[i]), "…") : lstr(&l[i]), 2); y += 6; d_title(x, y, "発動の条件"); bo_y = y + 22; bo_needs(s, all > room ? room - 1 : room); if (all > room) row12(fm("ほか%d件", bo_rest), bo_restok); }
    d_rect(x, 330, 330, 1, 2); d_text12(x, 338, fm("勲章の称号 「%s」 %s", s->award.name, award_text(&s->award)), 7); if (m) d_text12(x, 354, fm("%s章  クリア%ld回  最短%ld日  結末 %d/%d", GRADE[m->grade], m->times, m->best, m->ne, m->all_ends), 8); else d_text12(x, 354, "まだ クリアしていません", 2); d_text12(x, 374, "X:挑む  Z:もどる", 2); }
Scene *board_new(void) { mset(&Bo, 0, sizeof Bo); Bo.s.tick = bo_tick; Bo.s.draw = bo_draw; bo_check(); return &Bo.s; }

/* ---- 進み具合 */
static struct { Scene s; Cur c; int guild; } St;
static int order(const Run *r, u8 *v) { int i, j, n = 0; u8 key[24]; for (i = 0; i < r->s.ns; i++) { int w = view(r, i); u8 k; if (w == V_HIDDEN) continue; k = (u8)((r->s.steps[i].goal ? 0 : 4) + w); for (j = n++; j > 0 && key[j - 1] > k; j--) key[j] = key[j - 1], v[j] = v[j - 1]; key[j] = k; v[j] = (u8)i; } return n; }
static int ready(const Run *r, int i) { const Step *q = &r->s.steps[i]; return view(r, i) == V_OPEN && (q->task.kind == TK_CHOICE || (step_deliver(q) && run_have(r, i) >= q->task.n)); }
int waiting(void) { const Run *r = P.run; int i; if (!r) return 0; if (finished(r)) return 1; for (i = 0; i < r->s.ns; i++) if (ready(r, i)) return 1; return 0; }
static Scene *gala_new(void); static Scene *choice_new(int i);
static int quit_act(int k) { if (k == 1) give_up(), game_save(); return POP; } static int hand_act(int k) { if (!k) hand_in(tmp); return POP; }
static int st_tick(Scene *s) {
    Run *r; u8 v[24]; int n, k, j; const Step *q; const char *t; (void)s; if (take_news()) { se(E_quest); if (St.guild) game_save(); return msg_push(msg_news()); } if (!(r = P.run)) return POP; if (St.guild && finished(r)) return g_to(gala_new()); n = order(r, v); if (ON(K_MENU) && !St.guild) { se(E_cancel); return POP; }
    k = cur_step(&St.c, n + St.guild, 15); if (k == BACK) return POP; if (k < 0) return STAY; if (k == n) { se(E_ok); return ask("このシナリオをやめますか？ 進み具合は消えます。あとで、はじめから挑めます。", "つづける", "やめる", quit_act); }
    k = v[k]; if (!St.guild || !ready(r, k)) { se(E_no); return STAY; } q = &r->s.steps[k]; se(E_ok); if (q->task.kind == TK_CHOICE) return g_push(choice_new(k)); tmp = k; j = q->task.kind == TK_GEAR ? pick_gear(&q->task) : -1; if (j >= 0) t = fm("荷物の中の「%s」をわたしますか？\n(はめてある核は もどってきます)", gear_name(&P.bag[j])); else t = fm("%s。わたしますか？", srep(step_goal(q), "をおさめる", "")); return ask(t, "わたす", "まだ持っておく", hand_act); }
static void st_row(void *me, int k, Row *r) { const Run *u = P.run; const u8 *v = me; int n = v[24], w, i; const Step *q; if (k >= n) { r->text = "このシナリオをやめる"; r->off = 1; return; } i = v[k]; w = view(u, i); q = &u->s.steps[i]; r->text = w == V_HINT && !q->goal ? "？？？" : q->name; r->icon = q->goal ? S_gem : q->extra ? S_coin : S_quest; if (w == V_DONE) r->right = "済", r->off = 1; else if (w == V_HINT) r->off = !q->goal; else { int ok = ready(u, i); r->mark = (u8)ok; r->right = q->task.kind == TK_CHOICE ? "えらぶ" : ok ? "わたせる" : q->task.n > 1 ? fm("%ld/%ld", MIN(run_have(u, i), q->task.n), q->task.n) : ""; } }
static void st_draw(Scene *sc) {
    static u8 v[25]; const Run *r = P.run; const Scn *s; const Step *q; int n, a, b, i, w, x = 286, y, g; N days; const char *t; (void)sc; d_master(); d_clear(0); d_shade(0, 0, 640, 400, 11); if (!r) return; s = &r->s; g = s->goal; days = run_days(r); n = order(r, v); v[24] = (u8)n;
    d_win(4, 4, 632, 72); d_title(16, 6, s->title); d_text12(420, 12, fm("難易度%s  %ld日目 / 目安%ld日", starstr(s->stars), days, s->par), days <= s->par ? 4 : 6); d_text(20, 32, "ゴール", 8); t = srep(step_goal(&s->steps[g]), "\n", " "); if (tw(t) > 540) d_text12(80, 34, t, 4); else d_text(80, 32, t, 4);
    toward(r, &a, &b); if (finished(r)) d_text(80, 52, "達成！ ギルドで報告しよう", 10); else if (r->open[g]) d_text(80, 52, "道はひらけた。あとは やりとげるだけ！", 10); else d_text12(80, 54, fm("ゴールへの道 %d/%d", a, b), 4), d_bar(190, 54, 300, 11, a, b, 8);
    d_win(4, 80, 262, 316); list(12, 92, 242, 15, n + St.guild, st_row, v, &St.c, 1); d_spr(S_coin, 14, 372); d_text12(34, 375, "おまけ(勲章の格が上がる)", 2); d_win(270, 80, 366, 316); if (St.c.i >= n) return; i = v[St.c.i]; q = &s->steps[i]; w = view(r, i);
    if (w == V_HINT && !q->goal) { d_text(x, 96, "？？？", 8); d_text12(x, 120, "まだ くわしいことは わからない。", 2); d_para(x, 146, 41, q->hint, 4); return; }
    d_text(x, 96, q->name, 8); if (q->client[0]) d_text12(x, 116, fm("依頼主 %s", q->client), 2); y = d_para(x, 136, 41, q->text, 4) + 6; d_title(x, y, "目的"); y = d_para(x, y + 23, 41, step_goal(q), 8); if (w == V_OPEN && q->task.n > 1) d_text(x, y, fm("いま %ld/%ld", MIN(run_have(r, i), q->task.n), q->task.n), 4), y += 20; if (w == V_HINT && q->hint[0]) y = d_para(x, y + 4, 41, q->hint, 15); if (w == V_DONE) { d_text(x, y, "なしとげた！", 10); if (r->choice[i]) d_para12(x, y + 20, 54, fm("えらんだこと：%s", q->opt[r->choice[i] - 1][0]), 4); }
    if (!medal(s->id)) t = step_reward(q); else for (t = "", a = 0; a < q->nr; a++) if (q->reward[a].kind == R_GOLD) t = fm("%s%ldG", t, MAX(q->reward[a].n / 2, 1)); if (*t) d_para12(x, 344, 54, fm("ほうび %s", t), 7);
    a = ready(r, i); d_text12(x, 378, St.guild ? a ? "X:すすめる  Z:もどる" : "Z:もどる" : a ? "これは ギルドで すすめられる  Z:もどる" : "Z:もどる", 2); }
Scene *story_new(int guild) { mset(&St, 0, sizeof St); St.s.tick = st_tick; St.s.draw = st_draw; St.guild = guild; return &St.s; }
static struct { Scene s; Cur c; int i; } Ch;
static int ch_tick(Scene *s) { int k; (void)s; k = cur_step(&Ch.c, P.run ? P.run->s.steps[Ch.i].nopt : 0, 4); if (k == BACK) return POP; if (k < 0) return STAY; se(E_rank); choose(Ch.i, k); return POP; }
static void ch_row(void *me, int k, Row *r) { (void)me; r->text = P.run->s.steps[Ch.i].opt[k][0]; }
static void ch_draw(Scene *s) { const Step *q; Line l[MAXL]; int n, h, y, k; (void)s; if (!P.run) return; q = &P.run->s.steps[Ch.i]; n = wrap(q->text, 46, l); h = 74 + 20 * n + RH * q->nopt; y = 190 - h / 2; d_win(110, y, 420, h); d_title(126, y - 6, q->name); for (k = 0; k < n; k++) d_text(128, y + 18 + 20 * k, lstr(&l[k]), 4); y += 28 + 20 * n; list(126, y, 388, 4, q->nopt, ch_row, 0, &Ch.c, 1); d_text12(128, y + RH * q->nopt + 12, "えらびなおしは できません。よく考えて。  Z:まだ決めない", 2); }
static Scene *choice_new(int i) { mset(&Ch, 0, sizeof Ch); Ch.s.tick = ch_tick; Ch.s.draw = ch_draw; Ch.s.over = 1; Ch.i = i; return &Ch.s; }

/* ---- 結びと授与 */
static struct { Scene s; int m, isnew, up, i, t; End *e; } Ga;
static int ga_tick(Scene *s) { int n; (void)s; if (Ga.m < 0) return POP; n = Ga.e->n; song = M_ending; if (Ga.t < 1000) Ga.t++; if (Ga.i == n && Ga.t == 30) se(E_rank); if (ON(K_OK) && Ga.t > (Ga.i == n ? 60 : 20)) { Ga.i++; Ga.t = 0; se(E_cursor); if (Ga.i > n) { Msg *m = msg(); int k = titles_pages(m); Ga.i--; game_save(); if (k) return g_to(&m->s); m->s.fin(&m->s); return POP; } } return STAY; }
static int ray(int a) { static const i8 C[13] = {100, 87, 50, 0, -50, -87, -100, -87, -50, 0, 50, 87, 100}; int k, m; a = (a % 360 + 360) % 360; k = a / 30; m = a % 30; return (C[k] * (30 - m) + C[k + 1] * m) / 30; }
static void ga_draw(Scene *s) {
    int k, y, n, r; const Medal *m; Line l[MAXL]; (void)s; d_master(); d_clear(1); for (k = 0; k < 70; k++) { u32 dy = exact ? T / 6 : 0; if ((T / 20 + k) % 7) d_rect((int)((N)k * 131 % 640), (int)((k * 71 + dy) % 400), 1, 1, k % 4 ? 12 : 8); } if (Ga.m < 0 || Ga.m >= P.nmedal) return; m = P.medals[Ga.m];
    if (Ga.i < Ga.e->n) { d_textc(320, 60, m->title, 8); d_textc(320, 86, fm("― %s ―", Ga.e->name), 4); n = wrap(Ga.e->v[Ga.i], 52, l); for (k = 0, y = 210 - n * 12; k < n; k++, y += 24) d_textc(320, y, lstr(&l[k]), 4); if (Ga.t > 20 && BLINK(20)) d_textc(320, 366, "▼", 8); return; }
    y = Ga.t < 30 ? 84 - (30 - Ga.t) * (30 - Ga.t) / 5 : 84; if (Ga.t >= 30) for (k = 0; k < 12; k++) { int a = (int)((k * 30 + (exact ? T / 2 : T / 24 * 6)) % 360), dx = ray(a), dy = ray(a - 90); for (r = 80; r < 200; r += exact ? 5 : 15) { int w = r / 40, yy = 156 + dy * r / 100; if (yy < 44 || yy >= 254) continue; d_rect(320 + dx * r / 100, yy, w, w, (r / 5 + k) % 2 ? 5 : 8); } }
    d_badge(248, y, 3, &m->badge, m->grade, Ga.t < 30 && !exact ? -200 : glint(0, 3)); if (Ga.t < 30) return; glitter(230, 70, 180, 180, 7); d_textc(320, 24, Ga.isnew ? "シナリオクリア！" : "ふたたび クリア！", 8); d_textc(320, 262, fm("「%s」の勲章(%s)", m->title, GRADE[m->grade]), 4); d_textc(320, 288, Ga.isnew ? "勲章を さずかった！" : Ga.up ? "勲章の格が 上がった！" : "またひとつ、思い出がふえた。", 8);
    if (Ga.isnew) d_textc(320, 314, fm("称号「%s」 %s", m->aname, award_text(&m->award)), 7); if (m->grade < 3) d_text12(170, 340, "おまけを全部すませると格が上がり、目安の日数以内なら さらに上がる。", 2); if (BLINK(20)) d_textc(320, 370, "▼", 8); }
static Scene *gala_new(void) { mset(&Ga, 0, sizeof Ga); Ga.s.tick = ga_tick; Ga.s.draw = ga_draw; Ga.m = finish(&Ga.e, &Ga.isnew, &Ga.up); if (Ga.m >= 0 && Ga.isnew) P.wear = Ga.m + 1; clamp_hp(); game_save(); return &Ga.s; }

/* ---- 飾り棚 */
#define COLS 7
#define ROWS 3
static int rest_at(int k) { int i; for (i = 0; i < nlib; i++) if (!medal(lib[i].id) && !k--) return i; return -1; }
/* まだ持っていない勲章は、形だけの影。中身を開かずに済むよう、形をおぼえておく */
static u8 shapes_[LEN(lib)]; static int shn = -1; static const void *shp;
static int shape_of(int i) { int k; if (shn != nlib || shp != lib[0].raw) { for (k = 0; k < nlib; k++) { Scn *s = lib_scn(k); shapes_[k] = s ? s->badge.shape : 0; } shn = nlib; shp = lib[0].raw; } return shapes_[i]; }
void shelf_draw(int x, int y, int cols, int rows, int top, int sel) {
    int r, c, w = cols * 72; for (r = 0; r < rows; r++) { int yy = y + r * 76; d_rect(x, yy, w, 66, 5); d_shade(x, yy, w, 66, 0); d_rect(x - 4, yy + 66, w + 8, 3, 15); d_rect(x - 4, yy + 69, w + 8, 5, 14); d_rect(x - 4, yy + 74, w + 8, 1, 0);
        for (c = 0; c < cols; c++) { int k = top + r * cols + c, bx = x + c * 72 + 12, by = yy + 14, i; if (k < P.nmedal) d_badge(bx, by, 1, &P.medals[k]->badge, P.medals[k]->grade, exact || sel == k ? glint(k, 1) : -200); else if ((i = rest_at(k - P.nmedal)) >= 0) { Badge b; mset(&b, 0, sizeof b); b.spr = -1; b.shape = (u8)shape_of(i); d_badge(bx, by, 1, &b, 0, -200); } if (sel == k) { d_frame(bx - 6, by - 8, 60, 60, 8); if (BLINK(16)) d_frame(bx - 7, by - 9, 62, 62, 4); } } } }
static struct { Scene s; int i, top; } Sh; static struct { Scene s; int i, page; } Zo; static Scene *zoom_new(int i);
static int sh_tick(Scene *s) { int n = P.nmedal, all = n, i, o = Sh.i, r; (void)s; for (i = 0; i < nlib; i++) all += !medal(lib[i].id); if (ON(K_CANCEL | K_MENU)) { se(E_cancel); return POP; } if (!all) return STAY; if (ON(K_LEFT)) Sh.i = (Sh.i + all - 1) % all; if (ON(K_RIGHT)) Sh.i = (Sh.i + 1) % all; if (ON(K_UP) && Sh.i >= COLS) Sh.i -= COLS; if (ON(K_DOWN) && Sh.i + COLS < all) Sh.i += COLS; if (o != Sh.i) se(E_cursor); r = Sh.i / COLS; if (r < Sh.top) Sh.top = r; if (r >= Sh.top + ROWS) Sh.top = r + 1 - ROWS; if (ON(K_OK)) { if (Sh.i < n) { se(E_ok); return g_push(zoom_new(Sh.i)); } se(E_no); } return STAY; }
static void sh_draw(Scene *s) { int c[4], i, x = 40; (void)s; d_master(); d_clear(0); d_win(4, 4, 632, 392); c[1] = c[2] = c[3] = 0; for (i = 0; i < P.nmedal; i++) c[P.medals[i]->grade & 3]++; d_title(16, 8, "勲章の飾り棚"); d_textr(620, 12, fm("%d個  金%d 銀%d 銅%d", P.nmedal, c[3], c[2], c[1]), 8); shelf_draw(68, 40, COLS, ROWS, Sh.top * COLS, Sh.i); glitter(68, 40, 504, 220, 5);
    if (Sh.i < P.nmedal) { const Medal *m = P.medals[Sh.i]; d_text(x, 280, m->title, 8); d_text(x + 300, 280, starstr(m->stars), 4); d_text(x, 302, fm("%s章   称号「%s」 %s", GRADE[m->grade], m->aname, award_text(&m->award)), 4); d_text12(x, 328, fm("%ld日目に授与  クリア%ld回  最短%ld日  見た結末 %d/%d", m->day, m->times, m->best, m->ne, m->all_ends), 4); d_text12(x, 370, "X:手にとって眺める  Z:もどる", 2); }
    else { d_text(x, 280, !nlib && !P.nmedal ? "まだ 何も飾られていない。" : "まだ 手にしていない勲章", 2); d_text12(x, 306, "シナリオをクリアすると、ここに勲章が飾られます。C級になり、ギルドを支援すると挑めます。", 2); d_text12(x, 370, "Z:もどる", 2); } }
Scene *shelf_new(void) { mset(&Sh, 0, sizeof Sh); Sh.s.tick = sh_tick; Sh.s.draw = sh_draw; return &Sh.s; }
static int zo_tick(Scene *s) { int n = P.nmedal, i = Zo.i, p = Zo.page, e, k; (void)s; if (ON(K_CANCEL | K_MENU) || !n) { se(E_cancel); return POP; } if (ON(K_LEFT)) Zo.i = (i + n - 1) % n, Zo.page = 0; if (ON(K_RIGHT)) Zo.i = (Zo.i + 1) % n, Zo.page = 0; for (e = k = 0; k < P.medals[Zo.i]->ne; k++) e += P.medals[Zo.i]->ends[k]->n; if (ON(K_DOWN)) Zo.page = (Zo.page + 1) % (e + 1); if (ON(K_UP)) Zo.page = (Zo.page + e) % (e + 1); if (i != Zo.i || p != Zo.page) se(E_cursor); if (ON(K_OK)) P.wear = P.wear == Zo.i + 1 ? 0 : Zo.i + 1, clamp_hp(), se(E_quest); return STAY; }
static void zo_draw(Scene *s) {
    const Medal *m; int x = 276, k, y, on_; (void)s; d_master(); d_clear(0); if (Zo.i >= P.nmedal) return; m = P.medals[Zo.i]; d_win(4, 4, 632, 392); d_rect(24, 40, 232, 232, 5); d_shade(24, 40, 232, 232, 0); d_frame(24, 40, 232, 232, 15); d_frame(27, 43, 226, 226, 14); d_badge(44, 60, 4, &m->badge, m->grade, glint(0, 4)); glitter(34, 50, 212, 212, 6); d_title(16, 8, m->title); d_textr(620, 12, fm("%d/%d", Zo.i + 1, P.nmedal), 2);
    d_text(x, 40, fm("%s章", GRADE[m->grade]), 8); d_text(x + 60, 40, starstr(m->stars), 4); on_ = P.wear == Zo.i + 1; d_text(x, 64, fm("称号「%s」", m->aname), 4); d_text(x, 84, award_text(&m->award), 7); if (on_) d_text12(x + 150, 88, "いま名のっている", 10); d_text(x, 112, fm("授与 %ld日目", m->day), 4); d_text(x, 132, fm("クリア %ld回   最短 %ld日", m->times, m->best), 4); d_text(x, 152, fm("見た結末 %d/%d", m->ne, m->all_ends), 4); d_rect(x, 178, 344, 1, 2);
    if (!Zo.page) { d_text12(x, 188, "上下で、見た結末を読みかえせます。", 2); for (k = 0, y = 208; k < m->all_ends; k++, y += 20) d_text(x, y, k < m->ne ? fm("「%s」", m->ends[k]->name) : "「？？？」", k < m->ne ? 8 : 2); }
    else { int p = Zo.page - 1; for (k = 0; k < m->ne; k++) { const End *e = m->ends[k]; if (p < e->n) { d_text(x, 188, fm("― %s ―", e->name), 8); d_para(x, 212, 42, e->v[p], 4); break; } p -= e->n; } }
    d_text12(24, 376, fm("左右:ほかの勲章  上下:結末を読む  X:%s  Z:もどる", on_ ? "ふだんの称号にもどす" : "この称号を名のる"), 2); }
static Scene *zoom_new(int i) { mset(&Zo, 0, sizeof Zo); Zo.s.tick = zo_tick; Zo.s.draw = zo_draw; Zo.i = i; return &Zo.s; }
