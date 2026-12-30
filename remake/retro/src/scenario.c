/* シナリオ。scenario.rs と一対一。ファイルの中身の検査は、PC でディスクを作るときに済ませてある(tools/mkscn.py)。
   ここでは、こわれたファイルで止まらないことだけを確かめる */
#include "game.h"
Entry lib[32]; int nlib; const char *scn_bad; const int LOOKS[6] = {S_lost, S_stone, S_bigchest, S_herb, S_fountain, S_camp}; const char *const GRADE[4] = {"", "銅", "銀", "金"};
static const struct { const char *n; int max; const char *u; } AW[14] = {{"最大HP", 12, "%"}, {"最大MP", 12, "%"}, {"攻撃", 10, "%"}, {"防御", 10, "%"}, {"魔力", 10, "%"}, {"速さ", 6, ""}, {"会心", 8, "%"}, {"お金", 30, "%"}, {"経験値", 15, "%"}, {"宝の落ちる率", 25, "%"}, {"核の落ちる率", 25, "%"}, {"売値", 20, "%"}, {"視界", 1, ""}, {"毎ターンHP回復", 1, "%"}};
int guild_lv(int s) { static const u8 L[6] = {2, 2, 2, 3, 4, 5}; return L[MIN(s, 5)]; }
char *award_text(const Award *a) { return fm("%s+%ld%s", AW[a->kind % 14].n, a->v, AW[a->kind % 14].u); }
void award_apply(const Award *a, Mods *m) { N v = a->v; switch (a->kind) { case 0: m->hp += v; break; case 1: m->mp += v; break; case 2: m->atk += v; break; case 3: m->def += v; break; case 4: m->mag += v; break; case 5: m->spd += v; break; case 6: m->crit += v; break; case 7: m->gold += v; break; case 8: m->exp += v; break; case 9: m->drop += v; break; case 10: m->core += v; break; case 11: m->sell += v; break; case 12: m->sight += v; break; default: m->regen += v; } }

/* ---- 読む。ものは 2KB ずつの置き場に並べ、まとめて返す */
typedef struct Chunk { struct Chunk *next; unsigned used, cap; } Chunk;
static Chunk *ar; static u8 fail;
static void *al(unsigned n) { static u8 junk[512]; void *p; n = (n + 3) & ~3u; if (!ar || ar->used + n > ar->cap) { unsigned c = MAX(n + sizeof(Chunk) + 4, 2000); Chunk *k = mem_get(c); if (!k) { fail = 1; return junk; } k->next = ar; k->cap = c; k->used = (sizeof(Chunk) + 3) & ~3u; ar = k; } p = (u8 *)ar + ar->used; ar->used += n; mset(p, 0, n); return p; }
static const char *rs(Rd *r) { unsigned n = r16(r); char *d; if (n > (unsigned)(r->e - r->p) || n > 3000) { r->bad = 1; return ""; } d = al(n + 1); mcpy(d, r->p, n); d[n] = 0; r->p += n; return d; }
static int cnt(Rd *r, int max) { int n = r16(r); if (n > max || n < 0) { r->bad = 1; return 0; } return n; }
static void rpages(Rd *r, Pages *p) { int i; p->n = cnt(r, 12); p->v = al(p->n * sizeof(char *) + 1); for (i = 0; i < p->n; i++) p->v[i] = rs(r); }
static N bound(Rd *r, N v, N a, N b) { if (v < a || v > b) { r->bad = 1; return a; } return v; }
static void rneeds(Rd *r, Needs *o) { int i, j; o->n = cnt(r, 12); o->v = al(o->n * sizeof(Need) + 1); for (i = 0; i < o->n; i++) { Need *n = &o->v[i]; n->n = r8(r); n->c = cnt(r, 24); n->of = al(n->c * sizeof(Cond) + 1); for (j = 0; j < n->c; j++) { static const i8 M[13] = {9, 50, 7, 0, N_SPECIES - 1, 0, 4, 0, 0, 0, 23, 23, 0}; Cond *c = &n->of[j]; c->kind = (u8)bound(r, r8(r), 0, 12); c->a = ri(r); c->b = ri(r); if (M[c->kind]) bound(r, c->a, 0, M[c->kind]); c->s = rs(r); c->t = rs(r); } } }
static void raward(Rd *r, Award *a) { a->name = rs(r); a->kind = (u8)bound(r, r8(r), 0, 13); a->v = bound(r, ri(r), 0, AW[a->kind].max); }
static void rstep(Rd *r, Step *q) {
    int i, n; Task *t = &q->task; q->name = rs(r); q->client = rs(r); q->goal = r8(r); q->extra = r8(r); q->text = rs(r); q->say = rs(r); q->hint = rs(r); q->rumor = rs(r); rneeds(r, &q->needs);
    t->kind = (u8)bound(r, r8(r), 0, TK_GEAR); t->a = ri(r); t->b = ri(r); t->n = ri(r); t->d = r8(r); t->f = ri(r); if (t->d != ANYWHERE) bound(r, t->d, 0, 7); { static const i8 M[18] = {N_SPECIES - 1, 0, 0, 0, 0, 0, 5, 0, 4, 0, 0, 0, 0, 2, 7, N_CORES - 1, N_ITEMS - 1, 6}; if (M[t->kind]) bound(r, t->a, 0, M[t->kind]); } if (t->kind == TK_CORE) bound(r, t->b, 1, 5); if (t->kind == TK_GEAR) bound(r, t->b, 0, 7);
    if (t->d == ANYWHERE && t->kind >= TK_FLOOR && t->kind <= TK_DUEL) r->bad = 1;
    if (r8(r)) { Duel *u = q->duel = al(sizeof(Duel)); u->name = rs(r); u->sp = (int)bound(r, (N)r32(r), 0, N_SPECIES - 1); u->lv = ri(r); u->hp = ri(r); u->atk = ri(r); u->def = ri(r); u->nm = cnt(r, 3); u->mates = al(4 * sizeof(int)); for (i = 0; i < u->nm; i++) u->mates[i] = (int)bound(r, (N)r32(r), 0, N_SPECIES - 1); u->word = rs(r); }
    q->nopt = n = cnt(r, 4); q->opt = al(n * 2 * sizeof(char *) + 1); for (i = 0; i < n; i++) q->opt[i][0] = rs(r), q->opt[i][1] = rs(r); rpages(r, &q->done);
    q->nr = n = cnt(r, 6); q->reward = al(n * sizeof(Reward) + 1); for (i = 0; i < n; i++) { static const u8 M[7] = {255, 255, N_ITEMS - 1, 7, 255, N_CORES - 1, 6}; Reward *w = &q->reward[i]; w->kind = (u8)bound(r, r8(r), 0, 6); w->a = r8(r); bound(r, w->a, 0, M[w->kind]); w->b = r8(r); w->c = r8(r); w->n = ri(r); if (w->kind == R_CORE) bound(r, w->b, 1, 5); if (w->kind == R_GEAR) bound(r, w->b, 0, 7), bound(r, w->c, 0, 12); } }
int scn_parse(Scn *s, const u8 *p, unsigned len) {
    Rd q, *r = &q; int i, n; q.p = p; q.e = p + len; q.bad = 0; ar = 0; fail = 0; mset(s, 0, sizeof *s); s->id = rs(r); s->ver = r16(r); s->title = rs(r); s->author = rs(r); s->stars = r8(r); s->rec = (int)bound(r, (N)r32(r), 0, 9); s->par = ri(r); rpages(r, &s->intro); rneeds(r, &s->needs);
    s->ns = n = cnt(r, 24); s->steps = al(n * sizeof(Step) + 1); for (i = 0; i < n && !q.bad && !fail; i++) { rstep(r, &s->steps[i]); if (s->steps[i].goal) s->goal = i; }
    s->ne = n = cnt(r, 8); s->ends = al(n * sizeof(Ending) + 1); for (i = 0; i < n && !q.bad && !fail; i++) { s->ends[i].name = rs(r); rneeds(r, &s->ends[i].needs); rpages(r, &s->ends[i].text); }
    s->badge.shape = r8(r) & 7; s->badge.c1 = r8(r) & 15; s->badge.c2 = r8(r) & 15; s->badge.spr = spr_id(rs(r)); if (s->badge.spr >= N_SMALL) s->badge.spr = -1; n = cnt(r, 288); if (n == 288 && q.e - q.p >= 288) { u8 *a = al(288); mcpy(a, q.p, 288); s->badge.art = a; q.p += 288; } else if (n) q.bad = 1; raward(r, &s->award);
    s->arena = (char *)ar; if (q.bad || fail || q.p != q.e || !s->ns || !s->ne) { scn_free(s); return 0; }
    for (i = 0; i < s->ns; i++) { int j, k; for (j = 0; j < s->steps[i].needs.n; j++) for (k = 0; k < s->steps[i].needs.v[j].c; k++) { Cond *c = &s->steps[i].needs.v[j].of[k]; if (c->kind == C_STEP || c->kind == C_CHOICE) if (c->a >= s->ns) { scn_free(s); return 0; } } } return 1; }
void scn_free(Scn *s) { Chunk *c = (Chunk *)s->arena, *n; for (; c; c = n) n = c->next, mem_free(c); mset(s, 0, sizeof *s); }

/* ---- 手もとの一覧。くわしく見るものだけを開く */
static Scn cur; static int curi = -1;
Scn *lib_scn(int i) { if (i < 0 || i >= nlib) return 0; if (curi != i) { if (curi >= 0) scn_free(&cur); curi = -1; if (!scn_parse(&cur, lib[i].raw + 8, lib[i].len - 8)) return 0; curi = i; } return &cur; }
static void forget(void) { if (curi >= 0) scn_free(&cur); curi = -1; }
void lib_clear(void) { int i; forget(); for (i = 0; i < nlib; i++) mem_free(lib[i].raw); nlib = 0; }
int lib_find(const char *id) { int i; for (i = 0; i < nlib; i++) if (!scmp(lib[i].id, id)) return i; return -1; }
int lib_add(u8 *raw, unsigned len) {
    Rd r; Scn s; Entry e; int i, k; if (len < 16 || mcmp(raw, "SLJ1", 4)) { mem_free(raw); return 0; } r.p = raw + 4; r.e = raw + 8; r.bad = 0; if (r32(&r) != fsum(SUM0, raw + 8, len - 8) || !scn_parse(&s, raw + 8, len - 8)) { mem_free(raw); return 0; }
    scpy(e.id, s.id, sizeof e.id); scpy(e.title, s.title, sizeof e.title); e.stars = s.stars; e.rec = s.rec; e.raw = raw; e.len = len; k = s.ver; scn_free(&s); forget();
    i = lib_find(e.id); if (i >= 0) { int v = lib_scn(i) ? cur.ver : 0; forget(); if (v >= k) { mem_free(raw); return 1; } mem_free(lib[i].raw); for (nlib--; i < nlib; i++) lib[i] = lib[i + 1]; } if (nlib >= LEN(lib)) { mem_free(raw); return 0; }
    for (i = nlib++; i > 0; i--) { const Entry *o = &lib[i - 1]; int d = o->stars != e.stars ? o->stars - e.stars : o->rec != e.rec ? o->rec - e.rec : scmp(o->title, e.title); if (d <= 0) break; lib[i] = *o; } lib[i] = e; return 1; }

/* ---- 文にする */
char *part(const char *t, int k) { const char *s = sfind(t, "/"); char *o; int n; if (!s) return k ? "" : join(t, ""); if (k) return join(s + 1, ""); n = (int)(s - t); o = keep(n + 1); mcpy(o, t, n); o[n] = 0; return o; }
const char *cond_text(const Scn *s, const Cond *c) { int a = (int)c->a; switch (c->kind) {
    case C_RANK: return fm("%s級以上", RANK[a]); case C_LV: return fm("Lv%d以上", a); case C_BOSS: return fm("%sのぬしに勝つ", DUNGEON[a].name); case C_QUESTS: return fm("ギルドの依頼を%d件達成", a); case C_KILLS: return fm("%sを通算%ld匹たおす", SPECIES[a].name, c->b); case C_ABYSS: return fm("底なしの穴の%d階へ行く", a); case C_TOWN: return fm("%sをLv%ldにする", PLACE[a], c->b);
    case C_CLEARED: return fm("「%s」をクリア", c->t); case C_ENDING: return fm("「%s」の結末「%s」", part(c->t, 1), part(c->t, 0)); case C_CLEARS: return fm("シナリオを%dつクリア", a); case C_DAY: return fm("%d日目をむかえる", a); case C_STEP: return fm("「%s」をすませる", s->steps[a].name); } return fm("「%s」の選択", s->steps[a].name); }
char *step_goal(const Step *q) {
    const Task *t = &q->task; int a = (int)t->a; const char *at = "", *fl = ""; if (q->say[0]) return (char *)q->say; if (t->d != ANYWHERE) at = fm("%sで", DUNGEON[t->d].name), fl = fm("%s 地下%ld階", DUNGEON[t->d].name, t->f);
    switch (t->kind) { case TK_HUNT: return fm("%s%sを%ld匹たおす", at, SPECIES[a].name, t->n); case TK_ANY: return fm("%sスライムを%ld匹たおす", at, t->n); case TK_VARIANT: return fm("%s変わったスライムを%ld匹たおす", at, t->n); case TK_CHEST: return fm("%s宝箱を%ld個あける", at, t->n); case TK_FLOOR: return fm("%sへ行く", fl); case TK_BOSS: return fm("%sのぬしに勝つ", DUNGEON[t->d].name);
    case TK_FIND: return fm("%sをさがす", fl); case TK_DUEL: return fm("%sで「%s」に勝つ", fl, q->duel ? q->duel->name : ""); case TK_TALK: return fm("%sをたずねる", PLACE[a]); case TK_CHOICE: return "ギルドで どうするか決める"; case TK_GOLD: return fm("%ldGをおさめる", t->n); case TK_GOO: return fm("スライムゼリーを%ld個おさめる", t->n); case TK_GEM: return fm("宝石を%ld個おさめる", t->n); case TK_HERB: return fm("%sを%ld本おさめる", HERB[a], t->n); case TK_ORE: return fm("%sの鉱石を%ld個おさめる", TIER[a], t->n);
    case TK_CORE: return fm("%sの核Lv%ldを%ld個おさめる", CORE_NAME[a], t->b, t->n); case TK_ITEM: return fm("%sを%ld個おさめる", ITEM[a].name, t->n); } return fm("%sの%s(より良い素材でも可)をおさめる", TIER[(int)t->b], KIND[a]); }
int step_deliver(const Step *q) { return q->task.kind >= TK_GOLD; }
static void rgear(const Reward *r, Gear *g) { gear_new(g, r->a, r->b); g->affix = r->c; g->plus = (u8)r->n; }
char *reward_text(const Reward *r) { Gear g; switch (r->kind) { case R_GOLD: return fm("%ldG", r->n); case R_GP: return fm("+%ldpt", r->n); case R_ITEM: return fm("%s×%ld", ITEM[r->a].name, r->n); case R_ORE: return fm("%sの鉱石×%ld", TIER[r->a], r->n); case R_GEM: return fm("宝石×%ld", r->n); case R_CORE: return fm("%sの核Lv%d×%ld", CORE_NAME[r->a], (int)r->b, r->n); } rgear(r, &g); return gear_name(&g); }
static char *rlist(const Reward *r, int n) { char *s = ""; int i; for (i = 0; i < n; i++) s = i ? fm("%s  %s", s, reward_text(&r[i])) : reward_text(r); return s; }
char *step_reward(const Step *q) { return rlist(q->reward, q->nr); }
static void give(const Reward *r) { int a = r->a; N i; Gear g; switch (r->kind) { case R_GOLD: P.gold += r->n; break; case R_GP: P.gp += r->n; break; case R_ITEM: P.items[a] += r->n; break; case R_ORE: P.ore[a] += r->n; P.ore_seen[a] = 1; break; case R_GEM: P.gem += r->n; break; case R_CORE: for (i = 0; i < r->n; i++) add_core(a, r->b); break; default: rgear(r, &g); bag_add(&g); } }

/* ---- 進める */
Medal *medal(const char *id) { int i; for (i = 0; i < P.nmedal; i++) if (!scmp(P.medals[i]->id, id)) return P.medals[i]; return 0; }
int met(const Run *r, const Cond *c) { int a = (int)c->a, i; Medal *m; switch (c->kind) {
    case C_RANK: return P.rank >= a; case C_LV: return P.lv >= a; case C_BOSS: return P.boss[a] > 0; case C_QUESTS: return P.quest_done >= a; case C_KILLS: return P.kills[a] >= c->b; case C_ABYSS: return P.abyss >= a; case C_TOWN: return P.town[a] >= c->b; case C_CLEARED: return medal(c->s) != 0;
    case C_ENDING: if ((m = medal(c->s)) != 0) for (i = 0; i < m->ne; i++) if (!scmp(m->ends[i]->name, part(c->t, 0))) return 1; return 0; case C_CLEARS: return P.nmedal >= a; case C_DAY: return P.day >= a; case C_STEP: return r && r->done[a]; } return r && r->done[a] && r->choice[a] == c->b + 1; }
static int nmet(const Run *r, const Need *n) { int i, k = 0; for (i = 0; i < n->c; i++) k += met(r, &n->of[i]); return k; }
int need(const Run *r, const Need *n) { return nmet(r, n) >= n->n; }
static int needs(const Run *r, const Needs *n) { int i; for (i = 0; i < n->n; i++) if (!need(r, &n->v[i])) return 0; return 1; }
int can_start(const Scn *s) { return P.rank >= MIN_RANK && P.town[GUILD] >= guild_lv(s->stars) && needs(0, &s->needs); }
int view(const Run *r, int i) { const Step *q = &r->s.steps[i]; return r->done[i] ? V_DONE : r->open[i] ? V_OPEN : q->goal || q->hint[0] ? V_HINT : V_HIDDEN; }
N run_days(const Run *r) { return P.day - r->day + 1; }
int pick_gear(const Task *t) { int i, k = -1, b = 9999; for (i = 0; i < P.nbag; i++) { const Gear *g = &P.bag[i]; int v = g->tier * 16 + g->plus * 2 + (g->affix > 0); if (g->kind == t->a && g->tier >= t->b && v < b) b = v, k = i; } return k; }
N run_have(const Run *r, int i) { const Task *t = &r->s.steps[i].task; int a = (int)t->a; switch (t->kind) { case TK_GOLD: return P.gold; case TK_GOO: return P.goo; case TK_GEM: return P.gem; case TK_HERB: return P.herb[a]; case TK_ORE: return P.ore[a]; case TK_CORE: return P.cores[a][(int)t->b - 1]; case TK_ITEM: return P.items[a]; case TK_GEAR: return pick_gear(t) >= 0; } return r->prog[i]; }
void toward(const Run *r, int *a, int *b) { const Needs *n = &r->s.steps[r->s.goal].needs; int i, k; *a = *b = 0; for (i = 0; i < n->n; i++) k = nmet(r, &n->v[i]), *a += MIN(k, n->v[i].n), *b += n->v[i].n; }
int finished(const Run *r) { return r->done[r->s.goal]; }
void news(const char *s) { char *d; if (P.nnews < LEN(P.news) && (d = sdup(s)) != 0) P.news[P.nnews++] = d; }
static void clear_news(void) { while (P.nnews) mem_free(P.news[--P.nnews]); }
static void drop_run(void) { if (P.run) { scn_free(&P.run->s); mem_free(P.run->raw); mem_free(P.run); P.run = 0; } }
static void reveal(int first) { Run *r = P.run; u8 v[24]; int i; if (!r) return; for (i = 0; i < r->s.ns; i++) v[i] = !r->open[i] && needs(r, &r->s.steps[i].needs); for (i = 0; i < r->s.ns; i++) if (v[i]) { const Step *q = &r->s.steps[i]; r->open[i] = 1; if (!first) news(q->goal ? fm("ゴールへの道がひらけた！\n「%s」 %s", q->name, step_goal(q)) : fm("あたらしい依頼「%s」\n%s", q->name, step_goal(q))); } }
int scn_start(int i) { Run *r = mem_get(sizeof(Run)); unsigned n = lib[i].len - 8; if (!r) return 0; mset(r, 0, sizeof *r); if (!(r->raw = mem_get(n)) || !scn_parse(&r->s, lib[i].raw + 8, n)) { mem_free(r->raw); mem_free(r); return 0; } mcpy(r->raw, lib[i].raw + 8, n); r->len = n; r->day = P.day; drop_run(); P.run = r; clear_news(); reveal(1); return 1; }
void give_up(void) { drop_run(); clear_news(); }
static void complete(int i) {
    Run *r = P.run; const Step *q; Reward w[6]; int n = 0, k, first; char *s; if (!r || r->done[i] || !r->open[i]) return; r->done[i] = 1; q = &r->s.steps[i]; if (r->choice[i] && q->opt[r->choice[i] - 1][1][0]) news(q->opt[r->choice[i] - 1][1]); for (k = 0; k < q->done.n; k++) news(q->done.v[k]);
    first = !medal(r->s.id); for (k = 0; k < q->nr; k++) if (first || q->reward[k].kind == R_GOLD) { w[n] = q->reward[k]; if (!first) w[n].n = MAX(w[n].n / 2, 1); n++; } for (k = 0; k < n; k++) give(&w[k]);
    s = fm("「%s」をなしとげた！", q->name); if (n) s = fm("%s\nほうび %s", s, rlist(w, n)); if (q->goal) s = join(s, "\nギルドへもどって報告しよう。"); news(s); reveal(0); }
/* 条件に合う依頼を進め、数がそろったものを終わらせる */
enum { BY_KILL, BY_FLOOR, BY_CHEST, BY_VISIT };
static void bump(int by, int x, int d, N f, int var, int duel) {
    Run *r = P.run; u8 v[24]; int i, n = 0; if (!r) return;
    for (i = 0; i < r->s.ns; i++) { const Task *t = &r->s.steps[i].task; int here = t->d == ANYWHERE || t->d == d, h = 0; if (!r->open[i] || r->done[i]) continue;
        switch (by) { case BY_KILL: h = here && (t->kind == TK_HUNT ? t->a == x && !duel : t->kind == TK_ANY ? 1 : t->kind == TK_VARIANT ? var : t->kind == TK_BOSS && !duel && x == BOSS0 + d); break; case BY_FLOOR: h = t->kind == TK_FLOOR && t->d == d && f >= t->f; break; case BY_CHEST: h = t->kind == TK_CHEST && here; break; default: h = t->kind == TK_TALK && t->a == x; } if (h) v[n++] = (u8)i; }
    for (i = 0; i < n; i++) if (++r->prog[v[i]] >= r->s.steps[v[i]].task.n) complete(v[i]); }
void on_kill(int sp, int var, int d, int duel) { bump(BY_KILL, sp, d, 0, var, duel); }
void on_floor(int d, N f) { bump(BY_FLOOR, 0, d, f, 0, 0); }
void on_chest(int d) { bump(BY_CHEST, 0, d, 0, 0, 0); }
void on_visit(int p) { bump(BY_VISIT, p, 0, 0, 0, 0); }
void on_reach(int i) { Run *r = P.run; if (r && i < r->s.ns && (r->s.steps[i].task.kind == TK_FIND || r->s.steps[i].task.kind == TK_DUEL)) complete(i); }
int hand_in(int i) {
    Run *r = P.run; const Step *q; const Task *t; int a, k; Gear g; if (!r) return 0; q = &r->s.steps[i]; t = &q->task; a = (int)t->a; if (!r->open[i] || r->done[i] || !step_deliver(q) || run_have(r, i) < t->n) return 0;
    switch (t->kind) { case TK_GOLD: P.gold -= t->n; break; case TK_GOO: P.goo -= t->n; break; case TK_GEM: P.gem -= t->n; break; case TK_HERB: P.herb[a] -= t->n; break; case TK_ORE: P.ore[a] -= t->n; break; case TK_CORE: P.cores[a][(int)t->b - 1] -= (u8)t->n; break; case TK_ITEM: P.items[a] -= t->n; break; default: k = pick_gear(t); g = P.bag[k]; bag_del(k); back_cores(&g); } complete(i); return 1; }
void choose(int i, int k) { Run *r = P.run; if (r && r->open[i] && !r->done[i] && k < r->s.steps[i].nopt) r->choice[i] = (u8)(k + 1), complete(i); }
int take_news(void) { reveal(0); return P.nnews; }
int rumors(const char **v, int cap) { Run *r = P.run; int i, n = 0; if (r) for (i = 0; i < r->s.ns && n < cap; i++) if (!r->done[i] && r->s.steps[i].rumor[0]) v[n++] = r->s.steps[i].rumor; return n; }
void tell_posted(void) {
    int i, j, n = 0; char *s = "掲示板に シナリオが貼り出されている！"; for (i = 0; i < nlib; i++) { Scn *q; for (j = 0; j < P.ntold; j++) if (!scmp(P.told[j], lib[i].id)) break; if (j < P.ntold) continue; if (P.rank < MIN_RANK || P.town[GUILD] < guild_lv(lib[i].stars) || !(q = lib_scn(i)) || !can_start(q)) continue;
        if (P.ntold == LEN(P.told)) { for (j = 1; j < P.ntold; j++) mcpy(P.told[j - 1], P.told[j], 33); P.ntold--; } scpy(P.told[P.ntold++], lib[i].id, 33); if (n++ < 6) s = fm("%s\n「%s」", s, lib[i].title); } if (n) news(s); }

/* ---- 結び */
void end_free(End *e) { int i; if (!e) return; for (i = 0; i < e->n; i++) mem_free(e->v[i]); mem_free(e->v); mem_free(e->name); mem_free(e); }
void medal_free(Medal *m) { int i; for (i = 0; i < m->ne; i++) end_free(m->ends[i]); mem_free(m); }
int finish(End **eo, int *isnew, int *up) {
    Run *r = P.run; const Scn *s; int i, k, e, grade; N days; Medal *m; const Ending *q; End *x; if (!r || !finished(r)) return -1; s = &r->s; for (e = 0; e < s->ne - 1; e++) if (needs(r, &s->ends[e].needs)) break; q = &s->ends[e]; days = run_days(r);
    for (i = 0, k = 1; i < s->ns; i++) if (s->steps[i].extra && !r->done[i]) k = 0; grade = 1 + k + (days <= s->par); clear_news();
    m = medal(s->id); *isnew = !m; *up = 1; if (m) { *up = grade > m->grade; m->grade = (u8)MAX(m->grade, grade); m->best = MIN(m->best, days); m->times++; }
    else { if (P.nmedal >= LEN(P.medals) || !(m = mem_get(sizeof(Medal)))) return -1; mset(m, 0, sizeof *m); scpy(m->id, s->id, sizeof m->id); scpy(m->title, s->title, sizeof m->title); m->stars = s->stars; m->badge = s->badge; scpy(m->emblem, s->badge.spr >= 0 ? SPR_NAME[s->badge.spr] : "", sizeof m->emblem); if (s->badge.art) mcpy(m->art, s->badge.art, 288), m->badge.art = m->art; scpy(m->aname, s->award.name, sizeof m->aname); m->award = s->award; m->award.name = m->aname; m->grade = (u8)grade; m->day = P.day; m->best = days; m->times = 1; P.medals[P.nmedal++] = m; }
    m->all_ends = s->ne; for (i = 0; i < m->ne; i++) if (!scmp(m->ends[i]->name, q->name)) break;
    if (i == m->ne && m->ne < 8 && (x = mem_get(sizeof(End))) != 0) { x->name = sdup(q->name); x->n = q->text.n; x->v = mem_get(x->n * sizeof(char *) + 1); for (k = 0; k < x->n; k++) x->v[k] = sdup(q->text.v[k]); m->ends[m->ne++] = x; } *eo = m->ends[MIN(i, m->ne - 1)];
    drop_run(); for (i = 0; P.medals[i] != m; i++) ; return i; }
