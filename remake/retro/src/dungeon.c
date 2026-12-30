/* 一画面ダンジョン。dungeon.rs と一対一 */
#include "game.h"
Dive D; u8 diving; Ev ev[24]; int nev;
static const i8 DX[4] = {0, 0, 1, -1}, DY[4] = {1, -1, 0, 0};
#define IX(x, y) ((y) * MN + (x))
#define IN(x, y) ((unsigned)(x) < MN && (unsigned)(y) < MN)
int lost_here(int d, N f);
static int iabs(int a) { return a < 0 ? -a : a; }
static int sgn(int a) { return a > 0 ? 1 : a < 0 ? -1 : 0; }

static void cave(u8 *m) {
    static u8 o[256]; int x, y, t; mset(m, T_WALL, 256); for (y = 1; y < MN - 1; y++) for (x = 1; x < MN - 1; x++) m[IX(x, y)] = (u8)pct(41);
    for (t = 0; t < 2; t++) { mcpy(o, m, 256); for (y = 1; y < MN - 1; y++) for (x = 1; x < MN - 1; x++) { const u8 *p = o + IX(x, y); int c = p[-17] + p[-16] + p[-15] + p[-1] + p[0] + p[1] + p[15] + p[16] + p[17]; m[IX(x, y)] = c >= 5; } } }
static void link_rooms(u8 *m, const i8 *a, const i8 *b) { int x = MIN(a[0], MN - 2), y = MIN(a[1], MN - 2), bx = MIN(b[0], MN - 2), by = MIN(b[1], MN - 2), h = pct(50); while (x != bx || y != by) { m[IX(x, y)] = T_FLOORING; if ((h && x != bx) || y == by) x += sgn(bx - x); else y += sgn(by - y); } m[IX(x, y)] = T_FLOORING; }
static void rooms(u8 *m) {
    i8 c[9][2]; int n = 0, gx, gy, i, j; mset(m, T_WALL, 256);
    for (gy = 0; gy < 3; gy++) for (gx = 0; gx < 3; gx++) { int w, h, x, y; if (n > 3 && pct(20)) continue; w = (int)range(2, 4); h = (int)range(2, 4); x = 1 + gx * 5 + (int)below(5 - w); y = 1 + gy * 5 + (int)below(5 - h); for (j = y; j < MIN(y + h, MN - 1); j++) for (i = x; i < MIN(x + w, MN - 1); i++) m[IX(i, j)] = T_FLOORING; c[n][0] = (i8)(x + w / 2); c[n++][1] = (i8)(y + h / 2); }
    for (i = 1; i < n; i++) { int best = 999, k = 0; for (j = 0; j < i; j++) { int d = iabs(c[j][0] - c[i][0]) + iabs(c[j][1] - c[i][1]); if (d < best) best = d, k = j; } link_rooms(m, c[i], c[k]); }
    for (i = 0; i < 2; i++) { int a = (int)below(n), b = (int)below(n); if (iabs(c[a][0] - c[b][0]) + iabs(c[a][1] - c[b][1]) < 9) link_rooms(m, c[a], c[b]); } }
/* 起点からの距離。届かない所は-1。結果は次に呼ぶまで有効 */
static u8 qu[256];
static int spread(const u8 *m, int s, i16 *d) { static const i8 S[4] = {16, -16, 1, -1}; int h = 0, n = 1, i; for (i = 0; i < 256; i++) d[i] = -1; qu[0] = (u8)s; d[s] = 0; while (h < n) { int c = qu[h++], k; for (k = 0; k < 4; k++) { int e = c + S[k]; if (m[e] != T_WALL && d[e] < 0) d[e] = d[c] + 1, qu[n++] = (u8)e; } } return n; }    /* 地図のふちはいつも岩 */
static int is_boss_floor(int d, N f) { return d == 7 ? f % 10 == 0 : f == DUNGEON[d].floors; }
void dive_new(int d) { mset(&D, 0, sizeof D); D.d = d; D.floor = 1; D.omen = P.omens[d]; D.start_exp = P.drops; D.start_gold = P.gold; P.dives++; diving = 1; dive_enter(1); }
N dive_lv(void) { return D.d == 7 ? 42 + (D.floor - 1) * 2 / 3 : DUNGEON[D.d].lv + D.floor - 1; }
int tile(int x, int y) { return IN(x, y) ? D.map[IX(x, y)] : T_WALL; }
int obj_at(int x, int y) { int i; for (i = 0; i < D.no; i++) if (D.objs[i].x == x && D.objs[i].y == y) return i; return -1; }
int foe_at(int x, int y) { int i; for (i = 0; i < D.nf; i++) if (D.foes[i].x == x && D.foes[i].y == y) return i; return -1; }
void obj_add(int x, int y, int k, int a, int b) { Obj *o; if (D.no >= LEN(D.objs)) return; o = &D.objs[D.no++]; o->x = (i8)x; o->y = (i8)y; o->k = (u8)k; o->a = (u8)a; o->b = (u8)b; }
static void obj_del(int i) { D.no--; for (; i < D.no; i++) D.objs[i] = D.objs[i + 1]; }
void foe_del(int i) { D.nf--; for (; i < D.nf; i++) D.foes[i] = D.foes[i + 1]; }
static Foe *foe_add(int x, int y, int sp) { Foe *f; if (D.nf >= LEN(D.foes)) D.nf--; f = &D.foes[D.nf++]; mset(f, 0, sizeof *f); f->x = f->ox = (i8)x; f->y = f->oy = (i8)y; f->sp = sp; f->duel = -1; return f; }

/* 一歩動いた先。氷の床では止まるまで滑る。壁なら -1 */
static int slide(int x, int y, int k) { int dx = DX[k], dy = DY[k], i; x += dx; y += dy; if (tile(x, y) == T_WALL) return -1; if (DUNGEON[D.d].hazard == HZ_ICE) for (i = 0; i < 14; i++) { if (tile(x, y) != T_HAZARD || tile(x + dx, y + dy) == T_WALL) break; x += dx; y += dy; } return IX(x, y); }
const i16 *route(int sx, int sy) { static i16 d[256]; int h = 0, n = 1, i, k; if (DUNGEON[D.d].hazard != HZ_ICE) { spread(D.map, IX(sx, sy), d); return d; } for (i = 0; i < 256; i++) d[i] = -1; qu[0] = (u8)IX(sx, sy); d[qu[0]] = 0; while (h < n) { int c = qu[h++]; for (k = 0; k < 4; k++) { int e = slide(c & 15, c >> 4, k); if (e >= 0 && d[e] < 0) d[e] = d[c] + 1, qu[n++] = (u8)e; } } return d; }

/* k をふさいでも、ほかの場所の行き来は変わらないか */
static int spare_cell(int k) {
    static const i8 R[8] = {-16, -15, 1, 17, 16, 15, -1, -17}; static u8 m[256]; static i16 d[256]; int i, n = 0, runs = 0, a, b;
    for (i = 0; i < 8; i += 2) if (D.map[k + R[i]] != T_WALL) n++;
    for (i = 0; i < 8; i += 2) if (D.map[k + R[i]] != T_WALL && D.map[k + R[i + 1]] != T_WALL && D.map[k + R[(i + 2) & 7]] != T_WALL) runs++;
    if (n - runs <= 1) return 1;        /* まわりだけでつながっている */
    a = spread(D.map, IX(D.x, D.y), d); mcpy(m, D.map, 256); m[k] = T_WALL; b = spread(m, IX(D.x, D.y), d); return b + 1 == a; }
void dive_place(void) {
    static u8 v[256]; Run *r = P.run; int i, k, j; if (!r || D.boss_floor) return;
    for (i = 0; i < r->s.ns; i++) { const Step *q = &r->s.steps[i]; const Task *t = &q->task; int duel = t->kind == TK_DUEL, n = 0, x, y; const i16 *d;
        if (!r->open[i] || r->done[i] || t->d != D.d || t->f != D.floor || (t->kind != TK_FIND && !duel)) continue;
        for (j = 0; j < D.nf; j++) if (D.foes[j].duel == i) break; if (j < D.nf) continue; for (j = 0; j < D.no; j++) if (D.objs[j].k == OB_TALE && D.objs[j].a == i) break; if (j < D.no) continue;
        d = route(D.x, D.y);
        for (j = 0; j < 2; j++) { for (k = n = 0; k < 256; k++) { if (D.map[k] != T_FLOORING || d[k] < 1 || obj_at(k & 15, k >> 4) >= 0 || foe_at(k & 15, k >> 4) >= 0) continue; if (!j && (d[k] < 5 || (duel && !spare_cell(k)))) continue; v[n++] = (u8)k; } if (n) break; }
        if (!n) continue; k = v[(int)below(n)]; x = k & 15; y = k >> 4;
        if (duel) { Foe *f = foe_add(x, y, q->duel ? q->duel->sp : 0); f->boss = 1; f->duel = i; } else obj_add(x, y, OB_TALE, i, (int)t->a); } }

static void gen_boss(void) {
    static const i8 C[4][2] = {{4, 5}, {11, 5}, {4, 9}, {11, 9}}; int x, y, i; Foe *f; mset(D.map, T_WALL, 256); for (y = 2; y < 14; y++) for (x = 2; x < 14; x++) D.map[IX(x, y)] = T_FLOORING;
    for (i = 0; i < 4; i++) { D.map[IX(C[i][0], C[i][1])] = T_WALL; if (pct(50)) D.map[IX(C[i][0], C[i][1] + 1)] = T_WALL; } D.x = 7; D.y = 13; D.map[IX(7, 13)] = T_UP; f = foe_add(7, 4, BOSS0 + (D.d < 7 ? D.d : D.floor == TRUE_BOSS_FLOOR ? 7 : (int)((D.floor / 10 - 1) % 7))); f->boss = 1; }
static void roll_foe(int x, int y) {
    const Dungeon *g = &DUNGEON[D.d]; N w[24], lv = dive_lv(); int i, n, sp, var = 0; Foe *f; for (i = 0; i < g->nt; i++) w[i] = g->table[i].w;
    if (pct(D.omen == 3 ? 28 : 6)) sp = METAL; else if (lv >= 10 && pct(D.omen == 8 ? 18 : 2)) sp = JEWEL; else sp = g->table[weighted(w, g->nt)].sp;
    if (pct(MIN(5 + lv / 4, 18) * (D.omen == 5 ? 4 : 1))) var = pct(8) ? 5 : (int)range(1, 4);
    f = foe_add(x, y, sp); f->var = var;
    if (sp != METAL && sp != JEWEL && sp != GOLD) { static const N A[4][4] = {{75, 25, 0, 0}, {50, 40, 10, 0}, {30, 40, 25, 5}, {18, 37, 30, 15}}; n = weighted(A[lv == 1 ? 0 : lv < 6 ? 1 : lv < 15 ? 2 : 3], 4); for (i = 0; i < n; i++) f->mates[i] = pct(45) ? sp : g->table[weighted(w, g->nt)].sp; f->nm = (u8)n; }
    f->awake = (u8)pct(45); }
static u8 fr[256]; static int nfr; static i16 dist[256];
static int take(int min, int *x, int *y) { int t, k; for (t = 0; t < 40; t++) { if (!nfr) return 0; k = (int)below(nfr); if (dist[fr[k]] >= min) { int i = fr[k]; fr[k] = fr[--nfr]; *x = i & 15; *y = i >> 4; return 1; } } return 0; }
static void gen(void) {
    const Dungeon *g = &DUNGEON[D.d]; static u8 m[256], v[256]; int i, n, s, afar, x, y, goal, k;
    for (;;) { if ((D.style == 0) != pct(12)) cave(m); else rooms(m); for (i = n = 0; i < 256; i++) if (m[i] == T_FLOORING) v[n++] = (u8)i; if (!n) continue; s = v[(int)below(n)]; n = spread(m, s, dist); afar = dist[qu[n - 1]]; if (n >= 70 && afar >= 13) break; }
    for (i = 0; i < 256; i++) D.map[i] = dist[i] < 0 ? T_WALL : m[i]; D.x = s & 15; D.y = s >> 4; D.map[s] = T_UP;
    for (i = n = 0; i < 256; i++) if (dist[i] * 4 >= afar * 3) v[n++] = (u8)i; goal = v[(int)below(n)]; D.map[goal] = T_DOWN;
    for (i = nfr = 0; i < 256; i++) if (dist[i] >= 2 && D.map[i] == T_FLOORING) fr[nfr++] = (u8)i;
    n = (int)range(1, 3) + (D.omen == 6 ? 3 : 0); for (i = 0; i < n; i++) if (take(4, &x, &y)) { k = dive_lv() >= 6 && pct(9); obj_add(x, y, k ? OB_MIMIC : OB_CHEST, 0, 0); }
    n = (int)range(1, 3) + (D.omen == 7 ? 5 : 0); for (i = 0; i < n; i++) if (take(2, &x, &y)) { static const N W[3] = {50, 25, 25}; k = weighted(W, 3); obj_add(x, y, OB_HERB, k, 0); }
    if (pct(22) && take(4, &x, &y)) obj_add(x, y, OB_FOUNTAIN, 0, 0); if (pct(14) && take(4, &x, &y)) obj_add(x, y, OB_STONE, 0, 0); if (lost_here(D.d, D.floor) && take(7, &x, &y)) obj_add(x, y, OB_LOST, 0, 0);
    n = (int)range(4, 6) + (dive_lv() > 15) + (D.omen == 2 ? 3 : 0); for (i = 0; i < n; i++) if (take(5, &x, &y)) roll_foe(x, y);
    if (g->hazard == HZ_NONE) return;
    n = (int)range(2, 4); for (i = 0; i < n; i++) { if (take(2, &x, &y)) { int j, c = (int)range(4, 9); for (j = 0; j < c; j++) { if (D.map[IX(x, y)] == T_FLOORING && obj_at(x, y) < 0 && iabs(x - D.x) + iabs(y - D.y) > 1) D.map[IX(x, y)] = T_HAZARD; k = (int)below(4); if (tile(x + DX[k], y + DY[k]) != T_WALL) x += DX[k], y += DY[k]; } } if (g->hazard == HZ_WARP) break; }
    if (g->hazard == HZ_ICE) {   /* 行けない場所や、下り階段へ行けなくなる場所ができたら、氷をやめる */
        const i16 *d = route(D.x, D.y); int bad = 0, more = 1; for (i = 0; i < 256; i++) if (D.map[i] != T_WALL && D.map[i] != T_HAZARD && d[i] < 0 && (D.map[i] == T_DOWN || obj_at(i & 15, i >> 4) >= 0)) bad = 1;
        mset(v, 0, 256); v[goal] = 1; while (more && !bad) { more = 0; for (i = 0; i < 256; i++) if (d[i] >= 0 && !v[i]) for (k = 0; k < 4; k++) { int e = slide(i & 15, i >> 4, k); if (e >= 0 && v[e]) { v[i] = 1; more = 1; break; } } }
        for (i = 0; i < 256; i++) if (d[i] >= 0 && !v[i]) bad = 1; if (bad) for (i = 0; i < 256; i++) if (D.map[i] == T_HAZARD) D.map[i] = T_FLOORING; }
    if (g->hazard == HZ_WARP) { for (i = k = 0; i < 256; i++) if (D.map[i] == T_HAZARD && k++ % 3) D.map[i] = T_FLOORING; if (take(6, &x, &y)) D.map[IX(x, y)] = T_HAZARD; } }
void dive_enter(N f) {
    D.floor = f; mset(D.seen, 0, 256); D.no = D.nf = 0; D.boss_floor = (u8)is_boss_floor(D.d, f); D.blessed = 0; D.style = D.d == 7 ? (int)((f - 1) / 5 % 4) : DUNGEON[D.d].style; qu_floor(D.d, f); on_floor(D.d, f); if (D.d == 7) P.abyss = MAX(P.abyss, f);
    if (D.boss_floor) gen_boss(); else gen(); dive_place(); D.ox = D.x; D.oy = D.y; look(); }

static int clear_line(int x0, int y0, int x1, int y1) { int dx = iabs(x1 - x0), dy = iabs(y1 - y0), sx = sgn(x1 - x0), sy = sgn(y1 - y0), x = x0, y = y0, e = dx - dy, e2; for (;;) { if (x == x1 && y == y1) return 1; if ((x != x0 || y != y0) && tile(x, y) == T_WALL) return 0; e2 = 2 * e; if (e2 > -dy) e -= dy, x += sx; if (e2 < dx) e += dx, y += sy; } }
u8 map_rev = 1;          /* 地図の見た目が変わるたびに進む */
void look(void) { int s = (int)MAX(5 + mods()->sight - (D.omen == 4 ? 2 : 0), 2), x, y; map_rev++; if (D.boss_floor) { mset(D.vis, 1, 256); mset(D.seen, 1, 256); return; } mset(D.vis, 0, 256); for (y = 0; y < MN; y++) for (x = 0; x < MN; x++) { int dx = x - D.x, dy = y - D.y; if (dx * dx + dy * dy <= s * s + 1 && clear_line(D.x, D.y, x, y)) D.vis[IX(x, y)] = D.seen[IX(x, y)] = 1; } }
void reveal_map(void) { map_rev++; mset(D.seen, 1, 256); }

static void put_ev(int k, int a, int b, char *s) { Ev *e; if (nev >= LEN(ev)) return; e = &ev[nev++]; e->k = (u8)k; e->a = a; e->b = b; e->s = s; }
#define MSG(s) put_ev(EV_MSG, 0, 0, s)
#define SFX(s) put_ev(EV_SFX, s, 0, 0)
N dive_tier(void) { return D.d == 7 ? range(5, 7) : D.d + 1; }
int core_drop_lv(N lv) { N x = below(100); return lv >= 32 && x < 8 ? 3 : lv >= 18 && x < 25 ? 2 : 1; }
int give_item(int i) { if (item_count() < P.bag_size) { P.items[i]++; return 1; } return 0; }
static void chest_loot(int big) {
    static const u8 I0[6] = {POTION, POTION, ANTIDOTE, ETHER, FIREBOTTLE, SMOKE}, I1[8] = {POTION, HIPOTION, ETHER, FIREBOTTLE, SLEEPDUST, MAPSCROLL, RETURN, SNACK}, I2[7] = {HIPOTION, HIPOTION, HIETHER, ELIXIR, SNACK, SLEEPDUST, MAPSCROLL};
    N lv = dive_lv(), w[5], mg = mods()->gold, n; int t, i, times = big ? 3 : 1; static const N B[5] = {20, 0, 45, 20, 25}, S[5] = {30, 27, 17, 11, 15}; for (i = 0; i < 5; i++) w[i] = big ? B[i] : S[i]; if (!big) w[4] += mods()->drop / 5;
    for (t = 0; t < times; t++) switch (big && !t ? 2 : weighted(w, 5)) {
        case 0: n = (15 + lv * 9) * range(80, 130) / 100 * (100 + mg + (D.omen == 1 ? 100 : 0)) / 100 * (big ? 4 : 1); P.gold += n; MSG(fm("%ldG 手に入れた。", n)); break;
        case 1: i = lv < 6 ? I0[(int)below(6)] : lv < 19 ? I1[(int)below(8)] : I2[(int)below(7)]; if (give_item(i)) MSG(fm("%sを手に入れた。", ITEM[i].name)); else { n = ITEM[i].price / 2; P.gold += n; MSG(fm("%sは持ちきれず %ldGにかえた。", ITEM[i].name, n)); } break;
        case 2: { Gear g; int tr = (int)dive_tier(); if (!big && pct(55)) tr--; gear_new(&g, (int)below(7), tr); if (big || pct(60)) g.affix = (u8)range(1, 12); if (pct(30)) g.plus = (u8)range(1, 2); MSG(fm("%sを手に入れた！", gear_name(&g))); if (P.nbag < 40) bag_add(&g); else { n = gear_price(&g) / 3; P.gold += n; MSG(fm("荷物がいっぱいなので %ldGにかえた。", n)); } break; }
        case 3: { const Dungeon *g = &DUNGEON[D.d]; int k[24], c = 0, l; for (i = 0; i < g->nt; i++) if (g->table[i].sp < N_CORES) k[c++] = g->table[i].sp; i = k[(int)below(c)]; l = core_drop_lv(lv + (big ? 15 : 0)); add_core(i, l); MSG(fm("%sの核Lv%dを手に入れた！", CORE_NAME[i], l)); break; }
        default: { int tr = (int)dive_tier(); n = range(1, 2); P.ore[tr] += n; P.ore_seen[tr] = 1; MSG(fm("%sの鉱石を%ld個手に入れた！", TIER[tr], n)); } }
    if (big && lv >= 12) P.gem++, MSG("宝石を手に入れた！"); }
static void arrive(void) {
    N lv = dive_lv(), n, mx; int o = obj_at(D.x, D.y), i, h; const Derived *d;
    if (o >= 0) { Obj k = D.objs[o]; switch (k.k) {
        case OB_CHEST: case OB_BIG: D.objs[o].k = OB_OPENED; SFX(E_chest); qu_chest(); on_chest(D.d); chest_loot(k.k == OB_BIG); break;
        case OB_HERB: obj_del(o); n = range(1, 2) + (D.omen == 7); P.herb[k.a] += n; SFX(E_pick); MSG(fm("%sを%ld本つんだ。", HERB[k.a], n)); break;
        case OB_FOUNTAIN: D.objs[o].k = OB_DRY; d = derived(); n = d->maxmp / 2; heal(d->maxhp / 2); heal_mp(n); SFX(E_heal); MSG("澄んだ泉の水を飲んだ。 HPとMPが回復した。"); break;
        case OB_STONE: obj_del(o); SFX(E_magic); switch ((int)below(3)) { case 0: reveal_map(); MSG("石碑に地図が刻まれている。 この階の地形がわかった。"); break; case 1: D.blessed = 1; MSG("石碑が光った。 この階にいる間 力がわいてくる。"); break; default: n = 8 + lv * 5; P.drops += n; MSG(fm("古い武勇伝を読んだ。 経験のしずく+%ld", n)); } break;
        case OB_LOST: obj_del(o); qu_lost(D.d); SFX(E_quest); MSG("迷子を見つけた！ 帰り道を教えてあげた。"); break;
        case OB_TALE: obj_del(o); SFX(E_quest); on_reach(k.a); break; } }
    switch (tile(D.x, D.y)) { case T_DOWN: put_ev(EV_STAIRS, 0, 0, 0); return; case T_UP: put_ev(EV_STAIRS, 1, 0, 0); return; case T_HAZARD: break; default: return; }
    h = DUNGEON[D.d].hazard; d = derived(); mx = d->maxhp;
    if (h == HZ_WATER) { SFX((D.x + D.y) & 1 ? E_splash2 : E_splash1); for (i = 0; i < D.nf; i++) { Foe *f = &D.foes[i]; if (!f->boss && iabs(f->x - D.x) + iabs(f->y - D.y) < 5 && pct(25)) f->awake = 1; } return; }
    if (h == HZ_WARP) { static u8 v[256]; int c = 0; for (i = 0; i < 256; i++) if (D.map[i] == T_FLOORING && obj_at(i & 15, i >> 4) < 0 && foe_at(i & 15, i >> 4) < 0) v[c++] = (u8)i; if (c) { i = v[(int)below(c)]; D.x = D.ox = i & 15; D.y = D.oy = i >> 4; SFX(E_warp); put_ev(EV_WARPED, 0, 0, 0); } return; }
    if (has(15)) return; n = 0; if (h == HZ_LAVA) n = MAX(mx * 4 / 100, 1) * (100 - MIN(d->m.res[1], 100)) / 100; else if (h == HZ_SPIKE) n = MAX(mx * 5 / 100, 1); else if (h == HZ_POISON) n = MAX(mx * (100 - MIN(d->m.res_poison, 100)) / 100 * 5 / 100, 0); if (n > 0) P.hp = MAX(P.hp - n, 1), SFX(E_hurt); }
static void move_foes(void) {
    static i16 ds[256]; N st = mods()->stealth; int px = D.x, py = D.y, i, k; spread(D.map, IX(px, py), ds);
    for (i = 0; i < D.nf; i++) { Foe *f = &D.foes[i]; int d, see, shy, chase, n = 0, ox[4], oy[4], b; if (f->boss) continue; d = iabs(f->x - px) + iabs(f->y - py); see = d <= 6 && clear_line(f->x, f->y, px, py);
        if (!f->awake) { if (see && d <= 4 && pct(MAX(18 - st * 3, 3))) f->awake = 1; continue; } shy = f->sp == METAL || f->sp == JEWEL || f->sp == GOLD; chase = see && pct(MAX(85 - st * 12, 15)); if (pct(f->sp == YELLOW ? 10 : 28)) continue;
        for (k = 0; k < 4; k++) { int x = f->x + DX[k], y = f->y + DY[k], t = tile(x, y); if (t == T_WALL || t == T_UP || t == T_DOWN || foe_at(x, y) >= 0 || obj_at(x, y) >= 0) continue; ox[n] = x; oy[n++] = y; } if (!n) continue;
        if (chase) { int bv = shy ? -1 : 1000; b = 0; for (k = 0; k < n; k++) { int v = ds[IX(ox[k], oy[k])]; if (v < 0) v = 99; if (shy ? v >= bv : v < bv) bv = v, b = k; } } else b = (int)below(n);
        if (ox[b] == px && oy[b] == py) { if (shy) continue; put_ev(EV_BATTLE, i, px - DX[D.dir] == f->x && py - DY[D.dir] == f->y ? -1 : 0, 0); return; } f->x = (i8)ox[b]; f->y = (i8)oy[b]; } }
void dive_step(int dir) {
    int dx = DX[dir], dy = DY[dir], nx, ny, i, t; nev = 0; D.dir = (u8)dir; D.ox = D.x; D.oy = D.y; for (i = 0; i < D.nf; i++) D.foes[i].ox = D.foes[i].x, D.foes[i].oy = D.foes[i].y; nx = D.x + dx; ny = D.y + dy; if (tile(nx, ny) == T_WALL) return;
    if ((i = foe_at(nx, ny)) >= 0) { put_ev(EV_BATTLE, i, !(D.foes[i].awake || D.foes[i].boss), 0); return; }
    if ((i = obj_at(nx, ny)) >= 0 && D.objs[i].k == OB_MIMIC) { obj_del(i); foe_add(nx, ny, MIMIC)->awake = 1; MSG("宝箱は ミミックだった！"); put_ev(EV_BATTLE, D.nf - 1, -1, 0); return; }
    D.x = nx; D.y = ny; D.steps++; P.steps++; arrive();
    if (tile(D.x, D.y) == T_HAZARD && DUNGEON[D.d].hazard == HZ_ICE) for (t = 0; t < 14; t++) { int a = D.x + dx, b = D.y + dy; if (tile(D.x, D.y) != T_HAZARD || tile(a, b) == T_WALL || foe_at(a, b) >= 0 || ((i = obj_at(a, b)) >= 0 && D.objs[i].k == OB_MIMIC)) break; D.x = a; D.y = b; arrive(); }
    if (has(12) && D.steps % 4 == 0) heal(1 + P.lv / 10); if (P.meal == 5 && D.steps % 6 == 0) heal(1 + P.lv / 12);
    if (P.hp <= 0) { look(); put_ev(EV_KO, 0, 0, 0); return; } for (i = 0; i < nev; i++) if (ev[i].k == EV_STAIRS || ev[i].k == EV_WARPED) break; if (i == nev) move_foes(); look(); }
