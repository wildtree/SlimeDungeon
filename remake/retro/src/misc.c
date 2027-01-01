/* 題名・記録選び・冒険者登録・レベルアップ・墓碑・結び */
#include "ui.h"
/* ---- 題名 */
static struct { Scene s; Cur c; u8 mode, seen; } Ti;
static int any(void) { return heads[0].on || heads[1].on || heads[2].on; }
static int del_act(int k) { if (k == 1) del_slot(slot); return POP; }
static int ti_tick(Scene *s) {
    int k; (void)s; song = M_title; heads_poll(); if (!Ti.mode) { if (!Ti.seen) { Ti.seen = 1; if (!any()) Ti.c.i = 1; } k = cur_step(&Ti.c, 4, 5); if (k < 0) return STAY; if ((k == 0 || k == 3) && !any()) { se(E_no); return STAY; } se(E_ok); if (k == 2) return g_push(opt_new()); Ti.mode = (u8)(k == 3 ? 3 : k + 1); Ti.c.i = Ti.c.top = 0; return STAY; }
    k = cur_step(&Ti.c, 3, 3); if (k == BACK) { static const u8 B[4] = {0, 0, 1, 3}; Ti.c.i = B[Ti.mode]; Ti.mode = 0; return STAY; } if (k < 0) return STAY;
    if (Ti.mode == 1 && heads[k].on) { int broke; Scene *t; se(E_ok); if (!load_slot(k)) { se(E_no); return say_one("記録を読めませんでした。\nユーザディスクを確かめてください。"); } slot = k; rseed(P.seed ^ T); broke = P.in_dive; t = town_new(0); if (broke) { come_home(); P.day++; new_day(); game_save(); } return g_reset_to(t); }
    if (Ti.mode == 2 && !heads[k].on) { extern Scene *naming_new(void); se(E_ok); slot = k; return g_to(naming_new()); } if (Ti.mode == 2) { se(E_no); return say_one("そこには すでに記録があります。空いている場所を選ぶか、「記録を消す」で消してください。"); }
    if (Ti.mode == 3 && heads[k].on) { se(E_ok); slot = k; return ask(fm("%s(Lv%ld)の記録を消しますか？ もとには戻せません。", heads[k].name, heads[k].lv), "やめる", "消す", del_act); } se(E_no); return STAY; }
static void ti_row(void *me, int k, Row *r) { static const char *const M[4] = {"つづきから", "はじめから", "設定", "記録を消す"}; (void)me; r->text = M[k]; r->off = (k == 0 || k == 3) && !any(); }
static void ti_draw(Scene *s) {
    static const char *const H[4] = {"", "どの記録で続けますか", "どこに記録しますか", "どの記録を消しますか"}; int k; (void)s; d_picpal(P_title); d_pic(P_title); d_texto(132, 380, "SlimeDungeon (c) 2026-2027 WildTree with Claude", 4);
    if (!Ti.mode) { d_win(246, 240, 148, 88); list(256, 249, 128, 5, 4, ti_row, 0, &Ti.c, 1); d_texto(224, 354, "Zキー:もどる  Xキー:決定", 4); if (!user_in) d_texto(200, 332, "ユーザディスクが入っていません", 8); return; }
    d_win(150, 252, 340, 124); d_title(166, 244, H[Ti.mode]); for (k = 0; k < 3; k++) { int y = 268 + k * 34, me = Ti.c.i == k; const Head *h = &heads[k]; if (me) d_rect(162, y, 316, 32, 6); if (!h->on) { d_text(174, y + 8, fm("%d  ── 空き ──", k + 1), me ? 4 : 2); continue; } d_text(174, y, fm("%d %s", k + 1, h->name), 4); d_textr(470, y, fm("Lv%ld %s級", h->lv, RANK[h->rank]), 8); d_text12(190, y + 18, fm("%ld日目  冒険%ld回  %ldG%s", h->day, h->dives, h->gold, h->hard ? "  いちどきり" : ""), 4); } }
Scene *title_new(void) { mset(&Ti, 0, sizeof Ti); Ti.s.tick = ti_tick; Ti.s.draw = ti_draw; return &Ti.s; }

/* ---- 冒険者登録 */
static const char *const KANA[3] = {"あいうえおはひふへほかきくけこまみむめもさしすせそや ゆ よたちつてとらりるれろなにぬねのわをん！？がぎぐげごばびぶべぼざじずぜぞぱぴぷぺぽだぢづでどっゃゅょーぁぃぅぇぉ・☆♪★ ", "アイウエオハヒフヘホカキクケコマミムメモサシスセソヤ ユ ヨタチツテトラリルレロナニヌネノワヲン！？ガギグゲゴバビブベボザジズゼゾパピプペポダヂヅデドッャュョーァィゥェォ・☆♪★ヴ", "ABCDEabcdeFGHIJfghijKLMNOklmnoPQRSTpqrstUVWXYuvwxyZ0123z456789   -.'                                 "};
static const char *const NAMES[2][5] = {{"アルト", "レオン", "カイ", "ハルト", "ノア"}, {"リーナ", "ミント", "ソフィ", "ユズ", "エマ"}};
#define NAME_MAX 8
static struct { Scene s; u8 step, girl, hard; int page, x, y, n; char nm[NAME_MAX][3]; Cur c; } Na;
static const char *chr(const char *s, int k) { char *o = keep(3); while (*s && k--) s += LEAD(*s) ? 2 : 1; o[1] = o[2] = 0; if (!*s) { o[0] = ' '; return o; } o[0] = s[0]; if (LEAD(*s)) o[1] = s[1]; return o; }
static void setname(const char *s) { for (Na.n = 0; *s && Na.n < NAME_MAX; Na.n++) { const char *c = chr(s, 0); mcpy(Na.nm[Na.n], c, 3); s += c[1] ? 2 : 1; } }
/* カーソルを動かす。空白のますは飛ばし、いちばん下の段(y=10)では項目ごとに動く */
static const u8 NCOL[5] = {0, 3, 6, 8, 10};
static int na_blank(void) { return Na.y < 10 && *chr(KANA[Na.page], Na.y * 10 + Na.x) == ' '; }
static void na_mv(int dx, int dy) {
    if (dx) { if (Na.y == 10) { int k = 3; while (NCOL[k] > Na.x) k--; Na.x = NCOL[(k + dx + 4) & 3]; } else do Na.x = (Na.x + dx + 10) % 10; while (na_blank()); }
    if (dy) do Na.y = (Na.y + dy + 11) % 11; while (na_blank()); }
static void na_turn(void) { Na.page = (Na.page + 1) % 3; while (na_blank()) Na.y--; }
static int na_tick(Scene *s) {
    int k, ox, oy, i; (void)s; song = M_town;
    if (Na.step == 0) { k = cur_step(&Na.c, 2, 2); if (k == BACK) return g_to(title_new()); if (k >= 0) { se(E_ok); Na.girl = (u8)(k == 1); setname(NAMES[k][(int)below(5)]); Na.step = 1; } return STAY; }
    if (Na.step == 1) { ox = Na.x; oy = Na.y; if (ON(K_LEFT)) na_mv(-1, 0); if (ON(K_RIGHT)) na_mv(1, 0); if (ON(K_UP)) na_mv(0, -1); if (ON(K_DOWN)) na_mv(0, 1); if (ox != Na.x || oy != Na.y) se(E_cursor);
        if (ON(K_CANCEL)) { se(E_cancel); if (Na.n) Na.n--; else Na.step = 0; } if (ON(K_SUB)) na_turn(), se(E_ok); if (ON(K_MENU)) Na.y = 10, Na.x = 9;
        if (ON(K_OK)) { if (Na.y < 10) { const char *c = chr(KANA[Na.page], Na.y * 10 + Na.x); if (c[0] != ' ' && Na.n < NAME_MAX) mcpy(Na.nm[Na.n++], c, 3), se(E_ok); else se(E_no); } else if (Na.x < 3) na_turn(), se(E_ok); else if (Na.x < 6) setname(NAMES[Na.girl][(int)below(5)]), se(E_ok); else if (Na.x < 8) { if (Na.n) Na.n--; se(E_cancel); } else if (!Na.n) se(E_no); else se(E_ok), Na.step = 2, Na.c.i = Na.c.top = 0; } return STAY; }
    k = cur_step(&Na.c, 2, 2); if (k == BACK) Na.step = 1; if (k < 0) return STAY; Na.hard = (u8)(k == 1); se(E_rank);
    { char n[34]; Scene *t; Msg *m; n[0] = 0; for (i = k = 0; i < Na.n; i++) scpy(n + k, Na.nm[i], 3), k += slen(Na.nm[i]); player_new(n, Na.girl, Na.hard, rnext()); new_day(); mset(P.omens, 0, sizeof P.omens); t = town_new(0); game_save(); m = msg();
        msg_add(m, fm("ようこそ、%sさん。冒険者ギルドへ！", P.name)); msg_add(m, "この町のまわりのダンジョンには、なぜかスライムしかいません。魔王も、さらわれた姫も、とくにいません。"); msg_add(m, "気が向いたら依頼を受けて、もぐって、帰って、眠る。それが ここの冒険者の暮らしです。"); msg_add(m, "まずは雑貨店で武器を買ってみてください。お守りにはヒールの核をはめておきました。それでは、よい一日を！"); return g_to(two(t, m)); } }
static void sex_row(void *me, int k, Row *r) { (void)me; r->text = k ? "女性" : "男性"; } static void hard_row(void *me, int k, Row *r) { (void)me; r->text = k ? "いちどきり" : "のんびり"; }
static void na_draw(Scene *s) {
    int k, x, y; (void)s; d_picpal(P_guild); d_pic(P_guild); d_shade(0, 0, 640, 400, 0); d_rect(400, 0, 240, 400, 0); d_shade(400, 0, 240, 400, 1); d_win(60, 30, 520, 50); d_title(76, 22, "冒険者登録"); d_text(90, 50, "名前", 8); for (k = 0, x = 140; k < NAME_MAX; k++, x += 22) { d_rect(x, 68, 18, 2, 2); if (k < Na.n) d_text(x, 50, Na.nm[k], 4); } d_text(340, 50, !Na.step ? "" : Na.girl ? "女性" : "男性", 4);
    if (Na.step == 0) { d_win(180, 120, 280, 120); d_text(204, 136, "性別を選んでください。", 4); d_text12(204, 156, "(能力に差はありません)", 2); list(204, 178, 160, 2, 2, sex_row, 0, &Na.c, 1); d_rect(390, 178, 48, 48, 0); d_spr(Na.c.i ? S_hero1_0_0 : S_hero0_0_0, 402, 190); }
    else if (Na.step == 1) { static const char *const L[4] = {"かな/カナ/英", "おまかせ", "消す", "決定"}; static const int X[4] = {146, 268, 356, 420}; const char *q = KANA[Na.page]; d_win(130, 96, 380, 292);
        for (y = 0; y < 10; y++) for (x = 0; x < 10; x++) { const char *c = chr(q, 0); int px = 152 + x * 32 + (x >= 5 ? 14 : 0), py = 110 + y * 24; if (*q) q += LEAD(*q) ? 2 : 1; if (Na.x == x && Na.y == y) d_rect(px - 5, py - 3, 26, 22, 6); if (*c != ' ') d_text(px, py, c, 4); }
        for (k = 0; k < 4; k++) { if (Na.y == 10 && Na.x >= NCOL[k] && Na.x < NCOL[k + 1]) d_rect(X[k] - 4, 354, tw(L[k]) + 8, 20, 6); d_text(X[k], 356, L[k], 8); } }
    else { d_win(110, 110, 420, 170); d_text(130, 124, "どんなふうに暮らしますか？", 4); list(130, 150, 380, 2, 2, hard_row, 0, &Na.c, 1); d_para(130, 200, 46, Na.c.i ? "たおれたら そこでおしまい。記録も消えます。覚悟のある冒険者向けです。" : "たおれても 救助隊が町へ運んでくれます。お金の1割と、身についていない経験の半分を失います。", 8); } }
Scene *naming_new(void) { mset(&Na, 0, sizeof Na); Na.s.tick = na_tick; Na.s.draw = na_draw; return &Na.s; }

/* ---- レベルアップ */
static struct { Scene s; u8 ch[3]; int n; Cur c; } Lv;
static void lv_roll(void) { se(E_level); Lv.n = level_choices(Lv.ch); Lv.c.i = 0; }
static int lv_tick(Scene *s) { int o = Lv.c.i; (void)s; if (!Lv.n) return POP; if (ON(K_LEFT)) Lv.c.i = (o + Lv.n - 1) % Lv.n; if (ON(K_RIGHT)) Lv.c.i = (Lv.c.i + 1) % Lv.n; if (o != Lv.c.i) se(E_cursor); if (ON(K_OK)) { level_up(Lv.ch[Lv.c.i]); if (P.pending_lv > 0) lv_roll(); else { se(E_quest); game_save(); return POP; } } return STAY; }
static void lv_draw(Scene *s) {
    static const int IC[6] = {S_sword, S_dagger, S_spear, S_staff, S_armor, S_gem}; int k, j, n; Line l[MAXL]; (void)s; d_master(); d_clear(1); for (k = 0; k < 40; k++) d_rect((int)((k * 97 + SL(3)) % 640), (int)((k * 53 + SL(2)) % 400), 2, 2, k % 3 ? 11 : 8);
    d_textc(320, 24, fm("レベルアップ！  Lv%ld → %ld", P.lv, P.lv + 1), 8); d_textc(320, 50, Lv.ch[0] >= 100 ? "五つごとの節目。身につける「特性」をひとつ選んでください。" : "眠っている間に経験が身についた。伸ばす力をひとつ選んでください。", 4);
    for (k = 0; k < Lv.n; k++) { int c = Lv.ch[k], x = 50 + k * 185, me = k == Lv.c.i, y = me ? 92 : 100, yy; const S2 *q = c >= 100 ? &PERK[c - 100] : &CARD[c]; d_win(x, y, 170, 200); if (me) d_frame(x - 2, y - 2, 174, 204, 8); d_rect(x + 45, y + 24, 80, 64, 0); d_frame(x + 45, y + 24, 80, 64, 2); d_spr(c >= 100 ? S_charm : IC[c], x + 77, y + 48); d_textc(x + 85, y + 102, q->a, 8); n = wrap(q->b, 18, l); for (j = 0, yy = y + 130; j < n; j++, yy += 18) d_textc(x + 85, yy, lstr(&l[j]), 4); }
    d_textc(320, 330, "左右で選んで Xキーで決定", 2); d_textc(320, 356, fm("力%ld 技%ld 速さ%ld 知恵%ld  基本HP%ld 基本MP%ld", P.st, P.te, P.sp, P.wi, P.base_hp, P.base_mp), 4); }
Scene *level_new(void) { mset(&Lv, 0, sizeof Lv); Lv.s.tick = lv_tick; Lv.s.draw = lv_draw; lv_roll(); return &Lv.s; }

/* ---- 墓碑と結び */
static struct { Scene s; int i, t, last; } En;
static int rip_tick(Scene *s) { (void)s; song = M_requiem; if (En.t < 1000) En.t++; if (En.t == 1) del_slot(slot); if (En.t > 60 && ON(K_OK)) { diving = 0; return g_reset_to(title_new()); } return STAY; }
static void rip_draw(Scene *s) { (void)s; d_picpal(P_rip); d_pic(P_rip); d_textc(323, 215, P.name, 4); d_win(40, 330, 560, 60); d_text(60, 342, fm("Lv%ld  %s級冒険者  %ld日を生きた", P.lv, RANK[P.rank], P.day), 4); d_text(60, 362, fm("スライム%ld匹  依頼%ld件  冒険%ld回", total_kills(), P.quest_done, P.dives), 8); }
Scene *rip_new(void) { mset(&En, 0, sizeof En); En.s.tick = rip_tick; En.s.draw = rip_draw; return &En.s; }
static const char *const E1[7] = {"スライムキングは 大きなあくびをした。", "「やれやれ、いい運動になった。\n　そなた、なかなか やるのう」", "べつに世界は救われなかった。\nもともと、危なくもなかったからだ。", "それでも町の人たちは 広場に机をならべ、\n一晩だけの ささやかな宴をひらいてくれた。", "ギルドの受付嬢が、そっと教えてくれた。\n「王さまの寝所の下に、もっと深い穴があるんです」", "あしたも 依頼は貼り出される。\n薬草は生え、スライムは はねる。", "スライムダンジョン\n\nあそんでくれて ありがとう"};
static const char *const E2[6] = {"しずくは 目を閉じたまま、ほほえんだ。", "最初のスライムは、たった一滴の雨だったという。\nさびしくて、ふたつに分かれたのだと。", "赤いの、青いの、かたいの、眠いの。\nみんな、そのひとしずくの つづきだった。", "あなたは 空になった小びんに 泉の水をくみ、\n来た道を ゆっくり のぼっていった。", "町では パンの焼けるにおいがして、\nギルドの扉は きょうも開いていた。", "スライムダンジョン ─ はじまりのしずく ─\n\n冒険は まだ つづいてもいい"};
static int end_tick(Scene *s) { (void)s; song = M_ending; if (En.t < 1000) En.t++; if (ON(K_OK) && En.t > 40) { En.i++; En.t = 0; if (En.i >= (En.last ? 6 : 7)) { Msg *m = msg(); int n; Scene *h; En.i--; P.cleared = 1; n = titles_pages(m); h = home(); game_save(); if (n) return g_reset_to(two(h, m)); m->s.fin(&m->s); return g_reset_to(h); } } return STAY; }
static void end_draw(Scene *s) {
    static const int MO[5] = {S_m00_0, S_m01_0, S_m02_0, S_m06_0, S_m12_0}; int k, n, y; Line l[MAXL]; (void)s; d_env(DUNGEON[6].env); d_clear(0); for (k = 0; k < 60; k++) if ((T / 20 + k) % 7) d_rect(k * 131 % 640, k * 71 % 260, 1, 1, k % 4 ? 4 : 8);
    d_sprx(En.last ? S_boss7 : S_boss6, 232, 70, -1, (int)(T / 24 % 2) * 3); for (k = 0; k < 5; k++) d_spr(MO[k] + (int)((T / 20 + k) % 2), 120 + k * 94, 222); n = wrap(En.last ? E2[En.i] : E1[En.i], 80, l); for (k = 0, y = 282; k < n; k++, y += 24) { char *o = keep(l[k].n + 1); mcpy(o, l[k].s, l[k].n); o[l[k].n] = 0; d_textc(320, y, o, 4); } if (En.t > 40 && BLINK(20)) d_textc(320, 376, "▼", 8); }
Scene *ending_new(int last) { mset(&En, 0, sizeof En); En.last = last; En.s.tick = end_tick; En.s.draw = end_draw; return &En.s; }
