/* ギルドの依頼と一日の始まり。quest.rs と一対一 */
#include "game.h"
static const char *const CLIENT[12] = {"パン屋のおかみ", "心配性の村長", "旅の商人", "町の子どもたち", "薬局の見習い", "貴族の執事", "ひまな学者", "漁師のじいさん", "新婚の夫婦", "劇団の座長", "鍛冶屋の弟子", "匿名希望"};
static const char *const REQ[11] = {"退治の依頼", "腕だめし", "ゼリー集め", "草つみ", "金属の調達", "核の収集", "探索の依頼", "ぬしへの挑戦", "迷子さがし", "宝さがし", "変わり種の調査"};
const char *q_title(const Quest *q) { return REQ[q->kind]; }
const char *q_client(const Quest *q) { return CLIENT[q->client % 12]; }
char *q_goal(const Quest *q) { const char *dn = DUNGEON[q->d].name; switch (q->kind) {
    case Q_HUNT: return fm("%sを%ld匹たおす", SPECIES[q->a].name, q->n); case Q_ANY: return fm("スライムを%ld匹たおす", q->n); case Q_GOO: return fm("スライムゼリーを%ld個納める", q->n); case Q_HERB: return fm("%sを%ld本納める", HERB[q->a], q->n); case Q_ORE: return fm("%sの鉱石を%ld個納める", TIER[q->a], q->n); case Q_CORE: return fm("%sの核(Lv1)を%ld個納める", CORE_NAME[q->a], q->n);
    case Q_FLOOR: return fm("%sの地下%d階へ行く", dn, q->a); case Q_BOSS: return fm("%sのぬしに勝つ", dn); case Q_LOST: return fm("%sで迷子をさがす", dn); case Q_CHEST: return fm("宝箱を%ld個あける", q->n); } return fm("変わったスライムを%ld匹たおす", q->n); }
const char *q_flavor(const Quest *q) { static const char *const H[3] = {"畑で昼寝をされて困っています。", "観察日記を書いたので、もうじゅうぶんです。", "うちの猫が こわがるんです。"};
    switch (q->kind) { case Q_HUNT: return H[q->client % 3]; case Q_ANY: return "特に理由はないが、減らしておいてほしい。"; case Q_GOO: return q->client & 1 ? "靴底にぬると 静かに歩けるんですよ。" : "新作のおやつに使います。"; case Q_HERB: return "棚がからっぽなの。よろしくね。"; case Q_ORE: return "いい金属だ。できれば自分で使いたいだろうが。"; case Q_CORE: return "部屋にかざると よく光るのです。"; case Q_FLOOR: return "どんな場所か、見てきて教えてほしい。"; case Q_BOSS: return "あいさつがわりに 一戦どうだね。"; case Q_LOST: return "「ちょっと見てくる」と言ったきり戻りません。"; case Q_CHEST: return "中身はさしあげます。数だけ知りたいのです。"; } return "いつもと違う子がいたら、記録してください。"; }
static N lost_floor(const Quest *q) { return MIN((N)q->a, DUNGEON[q->d].floors - 1); }
int lost_here(int d, N f) { int i; for (i = 0; i < P.nq; i++) { const Quest *q = &P.quests[i]; if (q->taken && q->kind == Q_LOST && q->d == d && !q->prog && lost_floor(q) == f) return 1; } return 0; }
N q_have(const Quest *q) { switch (q->kind) { case Q_GOO: return P.goo; case Q_HERB: return P.herb[q->a]; case Q_ORE: return P.ore[q->a]; case Q_CORE: return P.cores[q->a][0]; } return q->prog; }
int q_done(const Quest *q) { return q_have(q) >= q->n; }
char *q_reward(const Quest *q) { const char *r; switch (q->r0) { case 1: r = ITEM[q->r1].name; break; case 2: r = fm("%sの鉱石", TIER[q->r1]); break; case 3: r = "宝石"; break; case 4: r = fm("%sの核", CORE_NAME[q->r1]); break; default: return fm("%ldG", q->gold); } return fm("%ldG と %s", q->gold, r); }
int quest_cap(void) { return 3 + (P.town[GUILD] >= 3) + (P.town[GUILD] >= 5); }
int quest_taken(void) { int i, n = 0; for (i = 0; i < P.nq; i++) n += P.quests[i].taken; return n; }
int quest_any_done(void) { int i; for (i = 0; i < P.nq; i++) if (P.quests[i].taken && q_done(&P.quests[i])) return 1; return 0; }
int quest_nth(int k) { int i; for (i = 0; i < P.nq; i++) if (P.quests[i].taken && !k--) return i; return -1; }
void quest_del(int i) { P.nq--; for (; i < P.nq; i++) P.quests[i] = P.quests[i + 1]; }

static void make(Quest *q) {
    static const u8 KS[8] = {Q_HUNT, Q_ANY, Q_GOO, Q_HERB, Q_CORE, Q_FLOOR, Q_LOST, Q_CHEST}; static const N KW[8] = {40, 12, 12, 12, 10, 12, 12, 9}; static const int RI[6] = {POTION, ETHER, RETURN, FIREBOTTLE, SNACK, HIPOTION};
    int top = 0, d, i, nk = 8, kind, sp, common; u8 ks[11]; N kw[11], w[24], fl, base, mul, gold; const Dungeon *g; for (i = 0; i < N_DUNGEONS; i++) if (dungeon_open(i)) top = i; d = top > 0 && pct(30) ? (int)below(top) : top; g = &DUNGEON[d];
    for (i = 0; i < 8; i++) ks[i] = KS[i], kw[i] = KW[i]; if (d > 0) { ks[nk] = Q_VARIANT; kw[nk++] = 6; ks[nk] = Q_ORE; kw[nk++] = 5; } if (d < 7 && P.boss[d] > 0) ks[nk] = Q_BOSS, kw[nk++] = 7; kind = ks[weighted(kw, nk)];
    for (i = 0; i < g->nt; i++) w[i] = g->table[i].sp == GOLD || (g->table[i].sp >= 12 && pct(50)) ? 0 : g->table[i].w; sp = g->table[weighted(w, g->nt)].sp; for (i = 0; g->table[i].sp != sp; i++) ; common = w[i] >= 25; fl = MIN(g->floors, P.abyss + 6);
    mset(q, 0, sizeof *q); q->kind = (u8)kind; q->d = d;
    switch (kind) { case Q_HUNT: q->a = sp; q->n = common ? range(4, 8) : range(2, 4); mul = 100; break; case Q_ANY: q->n = range(6, 12) + d; mul = 90; break; case Q_GOO: q->n = range(5, 9) + d * 2; mul = 90; break; case Q_HERB: q->a = (int)below(3); q->n = range(3, 6) + d / 2; mul = 90; break; case Q_ORE: q->a = MIN(d, 6); q->n = range(1, 2); mul = 190; break; case Q_CORE: q->a = sp < N_CORES ? sp : 0; q->n = common ? 2 : 1; mul = 140; break;
    case Q_FLOOR: q->a = (int)range((fl + 1) / 2, fl); q->a = MAX(q->a, 2); q->n = 1; mul = 100; break; case Q_BOSS: q->n = 1; mul = 170; break; case Q_LOST: q->a = (int)range(1, MIN(fl - 1, 4)); q->n = 1; mul = 130; break; case Q_CHEST: q->n = range(3, 6); mul = 90; break; default: q->n = range(1, 3); mul = 140; }
    base = 40 + g->lv * 16 + g->lv * g->lv * 3 / 2; gold = base * mul / 100; gold = gold * (90 + below(30)) / 100 * (100 + 5 * (P.town[GUILD] - 1)) / 100;
    if (pct(35 + mul / 10)) switch ((int)below(10)) { case 0: case 1: case 2: case 3: case 4: q->r0 = 1; q->r1 = (u8)RI[(int)below(d < 2 ? 4 : 6)]; break; case 5: case 6: q->r0 = 2; q->r1 = (u8)MIN(d + 1, 7); break; case 7: if (d > 2) { q->r0 = 3; break; } /* 下へ */ default: q->r0 = 4; q->r1 = (u8)(sp < N_CORES ? sp : 1); }
    q->limit = P.day + range(5, 9); q->gold = gold / 5 * 5; q->gp = (2 + d * 2) * MAX(mul, 100) / 100; q->client = (u8)below(60); }
void refill(void) { int want = 4 + (P.town[GUILD] >= 2) + (P.town[GUILD] >= 4), guard = 0, i; Quest q; while (P.nq - quest_taken() < want && guard < 60) { guard++; make(&q); for (i = 0; i < P.nq; i++) { const Quest *x = &P.quests[i]; if (x->kind == q.kind && (x->a == q.a || q.kind != Q_HUNT)) break; } if ((i == P.nq || guard > 40) && P.nq < Q_MAX) P.quests[P.nq++] = q; } }
int new_day(void) { int i, k, before = quest_taken(), lost; for (i = k = 0; i < P.nq; i++) { Quest *q = &P.quests[i]; if (q->taken ? q->limit >= P.day : q->limit > P.day && !pct(30)) P.quests[k++] = *q; } P.nq = k; lost = before - quest_taken(); refill(); for (i = 0; i < N_DUNGEONS; i++) P.omens[i] = pct(45) ? 0 : (u8)range(1, 8); return lost; }
char *quest_report(int i) {
    Quest q = P.quests[i]; quest_del(i); switch (q.kind) { case Q_GOO: P.goo -= q.n; break; case Q_HERB: P.herb[q.a] -= q.n; break; case Q_ORE: P.ore[q.a] -= q.n; break; case Q_CORE: P.cores[q.a][0] -= (u8)q.n; }
    P.gold += q.gold; P.gp += q.gp; P.quest_done++; switch (q.r0) { case 1: P.items[q.r1]++; break; case 2: P.ore[q.r1]++; P.ore_seen[q.r1] = 1; break; case 3: P.gem++; break; case 4: add_core(q.r1, 1); } return fm("「%s」達成！\n報酬 %s\nギルドポイント +%ld", q_title(&q), q_reward(&q), q.gp); }
int rank_req(int rank, N *gp, int *boss) { if (rank >= 9) return 0; *gp = RANK_GP[rank + 1]; *boss = rank + 1 >= 2 ? rank - 1 : -1; return 1; }
int rank_ready(void) { N g; int b; return rank_req(P.rank, &g, &b) && P.gp >= g && (b < 0 || P.boss[b] > 0); }
#define EACH(c) { int i; for (i = 0; i < P.nq; i++) { Quest *q = &P.quests[i]; if (q->taken && (c)) q->prog = MIN(q->prog + 1, q->n); } }
void qu_kill(int sp, int var) EACH(q->kind == Q_ANY || (q->kind == Q_HUNT && q->a == sp) || (q->kind == Q_VARIANT && var) || (q->kind == Q_BOSS && sp == BOSS0 + q->d))
void qu_chest(void) EACH(q->kind == Q_CHEST)
void qu_floor(int d, N f) { int i; for (i = 0; i < P.nq; i++) { Quest *q = &P.quests[i]; if (q->taken && q->kind == Q_FLOOR && q->d == d && f >= q->a) q->prog = 1; } }
void qu_lost(int d) { int i; for (i = 0; i < P.nq; i++) { Quest *q = &P.quests[i]; if (q->taken && q->kind == Q_LOST && q->d == d && !q->prog) { q->prog = 1; break; } } P.rescued++; }
