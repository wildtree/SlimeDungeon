/* 戦闘の画面 */
#include "ui.h"
#define SUBROWS 5 /* 技・魔法・道具の一覧に見える行数 */
enum { NOTES, CMD, TECHS, SPELLS, ITEMS, TARGET, SPOILS };
typedef struct { int x, y, c, t; char s[14]; } Pop;
static struct { Scene s; int idx, ph, tg, wait, q, shake, fx, ft, nl, np, ns, nh, tc; Cur c, sc; Act act; char log[3][100]; Pop pop[10]; int flash[4], melt[4]; u8 shown[4]; N hpv[4]; char *sp[26]; } F;
static int sprite(const Enemy *e) { return e->sp >= BOSS0 ? S_boss0 + e->sp - BOSS0 : e->sp == METAL ? S_metal0 + MAX(MIN(e->tier, 7), 1) - 1 : S_s00 + e->sp; }
static void pos(int i, int *x, int *y, int *w) { if (B.boss) { static const int X[3] = {8, 304, 312}, Y[3] = {288, 288, 216}; if (!i) { *x = 112; *y = 262; *w = 176; return; } *x = X[(i - 1) % 3]; *y = Y[(i - 1) % 3]; *w = 80; return; } *x = 200 - B.ne * 46 + 6 + i * 92; *y = 268 - (i & 1) * 14; *w = 80; if (!exact) *x &= ~7; }     /* 8ドットにそろえると、絵をずらさずに置けて速い */
static void pop_add(int x, int y, const char *s, int c) { Pop *p; int i; if (F.np == LEN(F.pop)) { for (i = 1; i < F.np; i++) F.pop[i - 1] = F.pop[i]; F.np--; } p = &F.pop[F.np++]; p->x = x; p->y = y; p->c = c; p->t = 0; scpy(p->s, s, sizeof p->s); }
static void pop_en(int i, const char *s, int c) { int x, y, w; pos(i, &x, &y, &w); pop_add(x + w / 2, y - (w > 100 ? 90 : 40), s, c); }
static void log1(const char *s) { F.nl = 1; scpy(F.log[0], s, sizeof F.log[0]); }
static int next(void) {
    static const u8 SP[4] = {44, 26, 14, 5}, EL[5] = {E_magic, E_fire, E_water, E_bolt, E_earth}; const Note *n; int i, k; N d; if (F.q >= B.nn) { clear_notes(); F.q = 0; return 0; } n = &B.notes[F.q++]; i = n->i; d = n->d;
    if (n->text[0]) { if (F.nl == 3) mcpy(F.log[0], F.log[1], sizeof F.log[0]), mcpy(F.log[1], F.log[2], sizeof F.log[0]), F.nl--; scpy(F.log[F.nl++], n->text, sizeof F.log[0]); } F.wait = SP[opt.speed & 3]; while (F.nh < B.ne) F.hpv[F.nh] = B.en[F.nh].hp, F.nh++;
    switch (n->fx) {
    case F_HIT: se(n->crit ? E_crit : E_hit); pop_en(i, fm("%ld", d), n->crit ? 8 : 4); F.flash[i] = 8; F.hpv[i] = MAX(F.hpv[i] - d, 0); if (n->crit) F.shake = 8, F.tc = 8; break; case F_MISS: se(E_miss); pop_en(i, "ミス", 2); break; case F_EHEAL: se(E_heal); pop_en(i, fm("+%ld", d), 10); F.hpv[i] += d; break;
    case F_DIE: se(E_die); F.melt[i] = 1; F.hpv[i] = 0; break; case F_GONE: F.shown[i] = 0; F.hpv[i] = 0; F.wait /= 2; break; case F_JOIN: se(E_pick); for (k = 0; k < B.ne; k++) if (is_alive(k)) { if (!F.shown[k]) F.flash[k] = 10; F.shown[k] = 1; F.melt[k] = 0; F.hpv[k] = B.en[k].hp; } break;
    case F_PHIT: se(E_hurt); F.shake = 12; F.tc = 6; pop_add(520, 92, fm("-%ld", d), 6); break; case F_PMISS: se(E_miss); break; case F_PHEAL: se(E_heal); if (d > 0) pop_add(520, 92, fm("+%ld", d), 10); break; case F_CAST: se(EL[i]); F.fx = i; F.ft = 22; F.wait = MAX(F.wait, 12); break; case F_SFX: se(i); } return 1; }
static void act(Act a, int t) { a.t = t; battle_begin(a); F.ph = NOTES; F.nl = 0; F.wait = 0; }
static void choose_t(int k, int x, int y, int tgt) { Act a; int v[4], n = alive(v); a.k = (u8)k; a.a = x; a.b = y; a.t = 0; if (n > 1 && (tgt || (k == A_SPELL && (x == SPIKE || x == SHADOW)) || (k == A_ITEM && x == SNACK))) { if (!is_alive(F.tg)) F.tg = v[0]; F.act = a; F.ph = TARGET; } else act(a, v[0]); }
static int bitem(int k) { int i; for (i = 0; i < N_ITEMS; i++) if (P.items[i] > 0 && ITEM[i].battle && !k--) return i; return -1; }
static int bitems(void) { int i, n = 0; for (i = 0; i < N_ITEMS; i++) n += P.items[i] > 0 && ITEM[i].battle; return n; }
static void sub(int p) { se(E_ok); F.sc.i = F.sc.top = 0; F.ph = p; }
static void spoils_free(void) { while (F.ns) mem_free(F.sp[--F.ns]); }
static int fg_tick(Scene *s) {
    int k, i, n, v[4]; u8 kk[3], ll[3]; Act a; (void)s; lag = 12; song = B.boss ? M_boss : M_battle; for (i = k = 0; i < F.np; i++) if (++F.pop[i].t < 40) F.pop[k++] = F.pop[i]; F.np = k; for (k = 0; k < 4; k++) { if (F.flash[k]) F.flash[k]--; if (F.melt[k] && ++F.melt[k] > 32) F.melt[k] = 0, F.shown[k] = 0; } if (F.shake) F.shake--; if (F.ft) F.ft--;
    a.a = a.b = a.t = 0;
    switch (F.ph) {
    case NOTES: if (F.wait > 0) { F.wait -= held & (K_OK | K_CANCEL) ? 3 : 1; return STAY; } if (next()) return STAY;
        switch (B.out) { case GOING: if (B.nqu) battle_step(); else if (B.asleep || B.shock) a.k = A_SLEEP, battle_begin(a); else F.ph = CMD; return STAY;
        case WIN: { char *t[26]; spoils(D.d, t, &n); for (i = 0; i < n; i++) F.sp[i] = sdup(t[i]); F.ns = n; F.ph = SPOILS; F.wait = 14; se(E_quest); return STAY; } case FLED: D.guts = B.used_guts; if (!D.foes[F.idx].boss) foe_del(F.idx); return POP; case LOSE: if (YES) return ko(); } return STAY;
    case CMD: k = cur_step(&F.c, 6, 6); switch (k) { case 0: se(E_ok); choose_t(A_ATTACK, 0, 0, 1); break; case 1: if (!techs(v)) se(E_no), log1(fm("%sの熟練度が2になると 技をひらめきます。", KIND[weapon()])); else sub(TECHS); break; case 2: if (!spells(kk, ll)) se(E_no), log1("お守りに核をはめると 魔法が使えます。"); else sub(SPELLS); break; case 3: if (!bitems()) se(E_no), log1("使える道具を持っていません。"); else sub(ITEMS); break; case 4: a.k = A_GUARD; act(a, 0); break; case 5: a.k = A_FLEE; act(a, 0); } return STAY;
    case TECHS: n = techs(v); k = cur_step(&F.sc, n, SUBROWS); if (k == BACK) F.ph = CMD; else if (k >= 0) { const Tech *t = &TECH[weapon()][v[k]]; if (P.mp < t->mp) se(E_no); else se(E_ok), choose_t(A_TECH, v[k], 0, !t->all && (t->hits == 1 || t->hits == 2)); } return STAY;
    case SPELLS: n = spells(kk, ll); k = cur_step(&F.sc, n, SUBROWS); if (k == BACK) F.ph = CMD; else if (k >= 0) { if (P.mp < spell_cost(kk[k], ll[k]) || kk[k] == MIMIC) se(E_no); else se(E_ok), choose_t(A_SPELL, kk[k], ll[k], 0); } return STAY;
    case ITEMS: k = cur_step(&F.sc, bitems(), SUBROWS); if (k == BACK) F.ph = CMD; else if (k >= 0) se(E_ok), choose_t(A_ITEM, bitem(k), 0, 0); return STAY;
    case TARGET: { int x[4], j, y, w, at = 0; n = alive(v); for (i = 0; i < n; i++) pos(v[i], &x[i], &y, &w); for (i = 1; i < n; i++) for (j = i; j > 0 && x[j - 1] > x[j]; j--) y = x[j], x[j] = x[j - 1], x[j - 1] = y, y = v[j], v[j] = v[j - 1], v[j - 1] = y; for (i = 0; i < n; i++) if (v[i] == F.tg) at = i;
        if (ON(K_LEFT | K_UP)) F.tg = v[(at + n - 1) % n], se(E_cursor); if (ON(K_RIGHT | K_DOWN)) F.tg = v[(at + 1) % n], se(E_cursor); if (ON(K_CANCEL)) se(E_cancel), F.ph = CMD; if (ON(K_OK)) se(E_ok), act(F.act, F.tg); return STAY; }
    case SPOILS: if (F.wait) { F.wait--; return STAY; } if (YES) { Foe f = D.foes[F.idx]; int sp = B.en[0].sp; Msg *m; D.guts = B.used_guts; D.kills++; foe_del(F.idx); m = msg();
        if (f.duel >= 0) obj_add(f.x, f.y, OB_CHEST, 0, 0); else if (f.boss) { N won = P.boss[sp - BOSS0]; obj_add(f.x, f.y, OB_BIG, 0, 0); if (D.d == 7) D.map[2 * MN + 7] = T_DOWN, map_rev++; if (won == 1 && (sp == BOSS0 + 6 || sp == BOSS0 + 7)) { m->s.fin(&m->s); return g_reset_to(ending_new(sp == BOSS0 + 7)); } if (won == 1) msg_add(m, fm("%sとの勝負に勝った！\n奥に大きな宝箱がある。", SPECIES[sp].name)); }
        titles_pages(m); if (m->n) return g_to(&m->s); m->s.fin(&m->s); return POP; } } return STAY; }
static void cmd_row(void *me, int k, Row *r) { static const char *const C[6] = {"たたかう", "技", "魔法", "道具", "防御", "逃げる"}; int v[4]; u8 a[3], b[3]; (void)me; r->text = C[k]; r->off = (u8)(k == 1 ? !techs(v) : k == 2 ? !spells(a, b) : k == 3 ? !bitems() : k == 5 ? B.boss : 0); }
static void sub_row(void *me, int k, Row *r) {
    int v[4]; u8 a[3], b[3]; (void)me; if (F.ph == TECHS) { const Tech *t; techs(v); t = &TECH[weapon()][v[k]]; r->text = t->name; r->right = fm("MP%ld", t->mp); r->off = P.mp < t->mp; } else if (F.ph == SPELLS) { N c; spells(a, b); c = spell_cost(a[k], b[k]); r->text = fm("%s%d", SPELL[a[k]].name, (int)b[k]); r->right = fm("MP%ld", c); r->off = P.mp < c || a[k] == MIMIC; } else { k = bitem(k); r->text = ITEM[k].name; r->right = fm("×%ld", P.items[k]); } }
#define MELT(i) (exact ? F.melt[i] / 2 : F.melt[i] / 8 * 4)
static void fg_draw(Scene *s) {
    static const u8 FC[5] = {13, 6, 12, 8, 7}, SC[5] = {8, 4, 6, 10, 12}; int sx = F.shake && exact ? (F.shake % 4 < 2 ? 3 : -3) : 0, o[4], i, j, k, x, y, w, n = B.ne, v[4]; const char *t; (void)s; d_env(DUNGEON[D.d].env); d_pic(P_battle); if (exact) { if (F.ft && F.ft % 6 < 3) d_shade(0, 0, 400, 320, FC[F.fx]); } else if (F.shake > 5) d_tint(F.tc); else if (F.ft % 12 > 5) d_tint(FC[F.fx]);     /* 遅い機械では、揺らしたり塗ったりするかわりに、色だけを変える */
    { int yy[4]; for (i = 0; i < n; i++) { pos(i, &x, &y, &w); for (j = i; j > 0 && yy[j - 1] > y; j--) yy[j] = yy[j - 1], o[j] = o[j - 1]; yy[j] = y; o[j] = i; } }
    for (j = 0; j < n; j++) { const Enemy *e; int h, id, big, br, fl, sel; i = o[j]; if (!F.shown[i]) continue; e = &B.en[i]; pos(i, &x, &y, &w); x += sx; h = w > 100 ? 144 : 72; id = sprite(e); for (k = 0; k < 5; k++) { int a = k < 2 ? 2 - k : k - 2; d_rect(x + w / 8 + a * 5, y - 3 + k, w * 3 / 4 - a * 10, 1, 0); }
        big = e->big && e->sp < BOSS0; if (F.melt[i] && !big) { d_melt(id, x, y - h, MELT(i)); continue; } br = e->sleep ? (int)(SL(40) % 2) * 3 : (SL(18) + i * 3) % 4 == 0 ? 2 : 0; fl = F.flash[i] && (exact ? F.flash[i] % 4 < 2 : F.flash[i] > 2) ? 4 : -1; if (big) { d_big(id, x + 8, y - h, fl, br, MELT(i)); if (F.melt[i]) continue; } else d_sprx(id, x, y - h, fl, br);
        if (e->var == 5) for (k = 0; k < 5; k++) if ((SL(8) + k) % 5 == 0) d_text12(x + 8 + k * 15, y - h + 10 + k * 37 % 50, "★", SC[k]);
        if (B.out == GOING) { int it = e->sleep ? I_IDLE : e->it, iy = y - h - 20 - (exact ? (int)(T / 20 % 2) : 0), q, bx; t = e->sleep ? "睡眠" : e->stun ? "動けない" : it_text(it, e->ia); q = tw12(t) + 22; bx = MAX(MIN(x + w / 2 - q / 2, 398 - q), 2); d_rect(bx, iy, q, 18, 1); d_frame(bx, iy, q, 18, it == I_BIG || it == I_BOOM || it == I_CHARGE || it == I_FUSE ? 6 : 2); d_spr(it_icon(it), bx + 2, iy + 1); d_text12(bx + 19, iy + 3, t, 4); if (e->poison) d_text12(x + w - 14, y - 22, "毒", 10); if (e->mirror) d_frame(x + 4, y - h, w - 8, h, 12), d_frame(x + 2, y - h - 2, w - 4, h + 4, 4); }
        sel = F.ph == TARGET && F.tg == i; if (sel) d_texto(x + w / 2 - 8, y - h - 40 + (int)(SL(10) % 2) * 2, "▼", 8); t = srep(e->label, "スライム", ""); if (!*t) t = e->label; k = MAX(MIN(x + w / 2 - tw12(t) / 2, 396 - tw12(t)), 2); d_rect(k - 2, y + 3, tw12(t) + 4, 13, 0); d_text12(k, y + 4, t, sel ? 8 : 4); d_bar(x + w / 2 - 34, y + 17, 68, 6, i < F.nh ? F.hpv[i] : 0, e->maxhp, 10);
        if (sel && stars(e->sp) >= 2) { t = e->weak ? fm("弱点:%s", ELEM[e->weak]) : "弱点:なし"; d_text12(x + w / 2 - tw12(t) / 2, y + 26, t, 8); } }
    d_win(4, 316, 392, 80); for (k = 0; k < F.nl; k++) if (tw(F.log[k]) > 368) d_text12(16, 330 + k * 19, F.log[k], 4); else d_text(16, 327 + k * 19, F.log[k], 4);
    d_rect(400, 0, 240, 400, 0); d_win(400, 0, 240, 128); status_panel(412, 12); x = 412;
#define ST(c, s, k) if (c) x = d_text12(x, 74, s, k) + 6
    ST(B.poison, "毒", 13); ST(B.asleep > 0, "眠り", 12); ST(B.shock, "しびれ", 8); ST(B.protect > 0, "守↑", 10); ST(B.rubber > 0, "弾力", 7); ST(B.mist > 0, "霧", 4); ST(B.reflect > 0, "反射", 12); ST(B.focus > 0, "集中", 13); ST(B.clone, "分身", 10); ST(B.blessed, "祝福", 8);
    if (P.worn[0]) d_spr(icon_of(weapon()), 410, 96), d_text12(430, 99, fm("%s 熟練%ld", gear_name(&P.equip[0]), wlv()), 4); d_win(400, 128, 240, 126); if (F.ph != NOTES && F.ph != SPOILS) list(412, 138, 216, 6, 6, cmd_row, 0, &F.c, F.ph == CMD); d_win(400, 254, 240, 146); n = 0; t = "";
    switch (F.ph) { u8 a[3], b[3]; case TECHS: n = techs(v); t = TECH[weapon()][v[MIN(F.sc.i, n - 1)]].desc; break; case SPELLS: n = spells(a, b); t = SPELL[a[MIN(F.sc.i, n - 1)]].desc; break; case ITEMS: n = bitems(); t = ITEM[bitem(MIN(F.sc.i, n - 1))].desc; break; case TARGET: t = "左右で相手を選んでください。"; break;
        case CMD: switch (F.c.i) { case 0: t = fm("%sの攻撃。%s", KIND[weapon()], KIND_DESC[weapon()]); break; case 1: t = "熟練度でひらめいた技を使う。"; break; case 2: t = "お守りの核にこめられた魔法を使う。"; break; case 3: t = "道具を使う。"; break; case 4: t = "かならず先に動き、被害を4割におさえる。MPも少しもどる。"; break; default: t = B.boss ? "ぬしからは逃げられない。" : "戦いから離れる。速いほど成功しやすい。"; } }
    if (n) list(412, 264, 212, SUBROWS, n, sub_row, 0, &F.sc, 1), d_para12(412, 362, 36, t, 8); else d_para(412, 266, 27, t, 4);
    for (i = 0; i < F.np; i++) { const Pop *p = &F.pop[i]; y = p->y - (exact && p->t < 10 ? p->t * 2 : 20) + (exact && p->t > 10 && p->t < 14 ? 3 : 0); d_texto(p->x - tw(p->s) / 2, y, p->s, p->c); }
    if (F.ph == SPOILS) { int h = 40 + 19 * F.ns; y = 150 - h / 2; d_win(16, y, 368, h); d_title(28, y - 8, "勝利！"); for (k = 0; k < F.ns; k++) if (tw(F.sp[k]) > 340) d_text12(32, y + 18 + k * 19, F.sp[k], 4); else d_text(32, y + 16 + k * 19, F.sp[k], 4); if (BLINK(20)) d_text(360, y + h - 20, "▼", 8); } }
static void fg_fin(Scene *s) { (void)s; spoils_free(); }
Scene *fight_new(int idx) { int i; mset(&F, 0, sizeof F); F.idx = idx; F.nh = B.ne; for (i = 0; i < B.ne; i++) F.shown[i] = 1, F.hpv[i] = B.en[i].hp, art_need(sprite(&B.en[i])); F.s.tick = fg_tick; F.s.draw = fg_draw; F.s.fin = fg_fin; return &F.s; }
