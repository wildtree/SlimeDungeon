/* ダンジョンの画面 */
#include "ui.h"
#define TL 24
#define STEP 8
static struct { Scene s; int anim, note, flash, intro, nl; u8 foot, wait; char log[5][132]; } Fi;
static void say(const char *s) { int i; if (Fi.nl == 5) { for (i = 1; i < 5; i++) mcpy(Fi.log[i - 1], Fi.log[i], sizeof Fi.log[0]); Fi.nl--; } scpy(Fi.log[Fi.nl++], s, sizeof Fi.log[0]); Fi.note = 150; }
static int down_act(int k) { if (!k) { se(E_stairs); dive_enter(D.floor + 1); return g_reset_to(field_new()); } return POP; }
static int up_act(int k) { if (!k) { N e = P.drops - D.start_exp; Scene *t; Msg *m; se(E_stairs); t = home(); m = msg_add(msg(), fm("無事に帰ってきた。 持ちかえった経験のしずく %ld\n宿で眠ると身につきます。", MAX(e, 0))); titles_pages(m); game_save(); return g_reset_to(two(t, m)); } return POP; }
int ko(void) { N g, e; Msg *m; Scene *t; if (P.hard) return g_reset_to(rip_new()); faint(&g, &e); diving = 0; m = msg_add(msg(), "……気がつくと、宿のベッドの上だった。"); msg_add(m, fm("救助隊が運んでくれたらしい。\nお金を%ldG、経験のしずくを%ld失った。", g, e)); titles_pages(m); t = town_new(INN); game_save(); return g_reset_to(two(t, m)); }
static int events(void) {
    int i; for (i = 0; i < nev; i++) { const Ev *e = &ev[i]; switch (e->k) { case EV_MSG: say(e->s); break; case EV_SFX: if (e->a == E_hurt) Fi.flash = 6; se(e->a); break; case EV_WARPED: fade = 8; break; case EV_BATTLE: se(E_encounter); battle_new(e->a, e->b); return g_push(fight_new(e->a));
        case EV_STAIRS: return e->a ? ask("町へもどる階段がある。帰りますか？", "町へ帰る", "まだここにいる", up_act) : ask("地下へつづく階段がある。おりますか？", "おりる", "まだここにいる", down_act); case EV_KO: return ko(); } } return STAY; }
static int fi_tick(Scene *s) {
    static const u8 SG[8] = {M_dungeon, M_cavern, M_dungeon, M_palace, M_cavern, M_palace, M_palace, M_cavern}; int i, dir, x, y; (void)s; if (!diving) return STAY; song = SG[D.d]; if (D.boss_floor) for (i = 0; i < D.nf; i++) if (D.foes[i].boss) song = M_requiem;
    if (Fi.note) Fi.note--; if (Fi.flash) Fi.flash--; if (Fi.intro) Fi.intro--; if (Fi.anim) { Fi.anim--; return STAY; }
    if (take_news()) { dive_place(); Fi.wait = 1; se(E_quest); return msg_push(msg_news()); } if (ON(K_MENU | K_CANCEL)) { se(E_ok); return g_push(menu_new()); }
    if (held & K_DOWN) dir = 0; else if (held & K_UP) dir = 1; else if (held & K_RIGHT) dir = 2; else if (held & K_LEFT) dir = 3; else { Fi.wait = 0; return STAY; } if (Fi.wait) return STAY;
    x = D.x; y = D.y; dive_step(dir); if (x != D.x || y != D.y) Fi.anim = STEP - 1, Fi.foot ^= 1; for (i = 0; i < nev; i++) if (ev[i].k == EV_STAIRS || ev[i].k == EV_BATTLE) Fi.wait = 1; return events(); }
static int slide_to(int a, int b) { return 8 + a * TL + (b - a) * TL * (STEP - Fi.anim) / STEP; }
static void fi_draw(Scene *s) {
    static const u16 AB[4][3] = {{0x112, 0x334, 0x667}, {0x211, 0x533, 0x966}, {0x121, 0x343, 0x686}, {0x213, 0x436, 0x86a}}; static const u8 V[5] = {0, 0, 1, 1, 2}; static Cell cell[256]; static u8 old; static int ow, oh; const Dungeon *g; const char *t; int x, y, i, k, fr, hz, wall, flr; Cell *c = cell; (void)s; if (!diving) return;
    g = &DUNGEON[D.d]; d_env(D.d == 7 ? AB[(int)(D.floor / 5 % 4)] : g->env); d_clear(0); fr = (int)(T / 24 % 2); wall = S_wall0_1 + D.style * 2; flr = S_floor0_0 + D.style * 3;
    switch (g->hazard) { case HZ_WATER: hz = S_water0 + fr; break; case HZ_LAVA: hz = S_lava0 + fr; break; case HZ_POISON: hz = S_poison0 + fr; break; case HZ_WARP: hz = S_warp0 + (int)(T / 10 % 2); break; case HZ_ICE: hz = S_ice; break; default: hz = S_spikes; }
    if (map_rev != old || wall != ow || hz != oh) { old = map_rev; ow = wall; oh = hz; for (y = i = 0; y < MN; y++) for (x = 0; x < MN; x++, i++, c++) { c->edge = c->dim = 0; if (!D.seen[i]) { c->spr = 255; continue; } c->dim = !D.vis[i];
        switch (D.map[i]) { case T_WALL:
#define OPN(a, b) (x + (a) >= 0 && x + (a) < MN && y + (b) >= 0 && y + (b) < MN && D.seen[i + (a) + (b) * 16] && D.map[i + (a) + (b) * 16] != T_WALL)
            if (OPN(0, 1)) c->spr = (u8)wall; else { k = 0; if (OPN(0, -1)) k |= 1; if (OPN(-1, 0)) k |= 2; if (OPN(1, 0)) k |= 4; if (OPN(-1, -1)) k |= 8; if (OPN(1, -1)) k |= 16; if (OPN(-1, 1)) k |= 32; if (OPN(1, 1)) k |= 64; c->spr = 254; c->edge = (u8)k; } break;
        case T_DOWN: c->spr = S_down; break; case T_UP: c->spr = S_up; break; case T_HAZARD: c->spr = (u8)hz; break; default: c->spr = (u8)(flr + V[(x * 7 + y * 13 + x * y) % 5]); } } }
    d_map(cell);
    for (i = 0; i < D.no; i++) { static const int ON_[9] = {S_chest, S_chest, S_bigchest, S_chest_open, S_herb, S_fountain, S_fountain, S_stone, S_lost}; const Obj *o = &D.objs[i]; int sx = 8 + o->x * TL, sy = 8 + o->y * TL; k = o->y * MN + o->x; if (!D.seen[k]) continue; d_spr(o->k == OB_TALE ? LOOKS[o->b % 6] : ON_[o->k], sx, sy); if (o->k == OB_TALE && BLINK(20)) d_texto(sx + 8, sy - 6, "!", 8); if (o->k == OB_DRY || !D.vis[k]) d_shade(sx, sy, TL, TL, 0); }
    for (i = 0; i < D.nf; i++) { static const u8 SH[4] = {6, 8, 10, 12}; const Foe *f = &D.foes[i]; int sx, sy, n; if (!D.vis[f->y * MN + f->x]) continue; if (Fi.anim) sx = slide_to(f->ox, f->x), sy = slide_to(f->oy, f->y); else sx = 8 + f->x * TL, sy = 8 + f->y * TL; k = (int)(f->awake ? (T / 14 + f->x) % 2 : T / 40 % 2); n = f->boss ? S_mboss_0 : f->sp == METAL ? S_mm0_0 + (D.d == 7 ? 6 : D.d) * 2 : S_m00_0 + f->sp * 2;
        d_spr(S_shadow, sx, sy); d_spr(n + k, sx, sy); if (f->var && T / 12 % 3) d_text12(sx + 14, sy - 2, "★", f->var == 5 ? SH[(int)(T / 8 % 4)] : 8); if (!f->awake && !f->boss) d_text12(sx + 15, sy - 3 - (int)(T / 30 % 2), "z", 4); }
    if (Fi.anim) x = slide_to(D.ox, D.x), y = slide_to(D.oy, D.y); else x = 8 + D.x * TL, y = 8 + D.y * TL; d_spr(S_shadow, x, y); d_sprx(S_hero0_0_0 + P.girl * 8 + D.dir * 2 + (Fi.anim ? Fi.foot : 0), x, y - 2, Fi.flash ? 6 : -1, 0);
    d_frame(4, 4, 392, 392, 14); d_rect(400, 0, 240, 400, 0); d_win(400, 0, 240, 62); d_text(412, 10, g->name, 4); d_text(412, 32, fm("地下%ld階", D.floor), 8); d_textr(628, 32, D.omen ? OMEN[D.omen].a : "", 6);
    d_win(400, 62, 240, 116); status_panel(412, 72); d_spr(S_coin, 410, 134); d_text(430, 134, fm("%ldG", P.gold), 8); d_text12(412, 156, fm("しずく %ld   かばん %ld/%ld", P.drops, item_count(), P.bag_size), 4);
    d_win(400, 178, 240, 96); y = 188; for (i = k = 0; i < P.nq && k < 5; i++) { const Quest *q = &P.quests[i]; int ok; if (!q->taken) continue; k++; ok = q_done(q); t = q_goal(q); if (!sbegin(t, "スライム")) t = srep(t, "スライムを", "を"); d_text12(410, y, scut(t, 14), ok ? 10 : 4); t = ok ? "済" : fm("%ld/%ld", q_have(q), q->n); d_text12(630 - tw12(t), y, t, 8); y += 16; }
    if (P.run) { const Run *r = P.run; for (i = 0; i < r->s.ns; i++) { const Step *q = &r->s.steps[i]; const Task *a = &q->task; if (!r->open[i] || r->done[i] || y > 258) continue; if (a->d != D.d && !(a->d == ANYWHERE && a->kind < 4)) continue; t = a->n > 1 ? fm("%ld/%ld", MIN(run_have(r, i), a->n), a->n) : ""; d_text12(410, y, scut(fm("◆%s", q->name), 14), 12); d_text12(630 - tw12(t), y, t, 8); y += 16; } } if (y == 188) d_text12(410, y, "受けている依頼はありません", 2);
    d_win(400, 274, 240, 126); { Line l[6], w[MAXL]; int n = 0, j, m; for (i = 0; i < Fi.nl; i++) { m = wrap(Fi.log[i], 36, w); for (j = 0; j < m; j++) l[n++ % 6] = w[j]; } for (i = MAX(n - 6, 0), y = 284; i < n; i++, y += 15) d_text12(410, y, lstr(&l[i % 6]), 4); } d_text12(410, 382, "矢印:歩く  S:手帳", 2);
    if (Fi.note && Fi.nl) { Line l[MAXL]; int n = wrap(Fi.log[Fi.nl - 1], 44, l), h = 16 + 18 * n, yy = D.y > 10 ? 14 : 386 - h; d_win(16, yy, 368, h); for (i = 0; i < n; i++) d_text(28, yy + 8 + 18 * i, lstr(&l[i]), 4); }
    if (Fi.intro) { t = fm("%s 地下%ld階", g->name, D.floor); x = tw(t) + 32; d_win(200 - x / 2, 30, x, 34); d_textc(200, 39, t, 8); } }
Scene *field_new(void) { mset(&Fi, 0, sizeof Fi); Fi.intro = 70; Fi.s.tick = fi_tick; Fi.s.draw = fi_draw; return &Fi.s; }
