/* 町でできること。town.rs と一対一 */
#include "game.h"
int terr; static char *no(char *s) { terr = 1; return s; }
#define START terr = 0
N sell_rate(N v) { return v * 35 / 100 * (100 + mods()->sell) / 100; }
void craft_cost(int t, N *o, N *j, N *g) { static const u8 O[8] = {0, 3, 4, 4, 5, 5, 6, 8}, J[8] = {4, 5, 8, 12, 16, 22, 30, 45}; *o = O[t]; *j = J[t]; *g = GEAR_PRICE[t] * 45 / 100; }
char *craft(int kind, int t) { N o, j, g; Gear w; START; craft_cost(t, &o, &j, &g); if (t > SMITH_TIER[P.town[SMITH]]) return no("その金属は まだ うちでは扱えん。"); if (P.ore[t] < o || P.goo < j) return no("材料が足りんぞ。"); if (P.gold < g) return no("お代が足りんぞ。"); if (P.nbag >= 40) return no("荷物がいっぱいだ。"); P.ore[t] -= o; P.goo -= j; P.gold -= g; gear_new(&w, kind, t); bag_add(&w); return fm("%sができたぞ！ 装備を忘れるなよ。", gear_name(&w)); }
void plus_cost(const Gear *g, N *o, N *j, N *m) { N n = g->plus + 1; *o = g->tier ? n : 0; *j = 3 * n + g->tier * 2; *m = GEAR_PRICE[g->tier] * n * 12 / 100; }
char *strengthen(int slot, int bag) { Gear *g; N o, j, m; START; if (slot >= 0) g = P.worn[slot] ? &P.equip[slot] : 0; else g = bag < P.nbag ? &P.bag[bag] : 0; if (!g) return no("なにを鍛えるんだ？"); if (g->plus >= 5) return no("これ以上は鍛えられん。最高の出来だ。"); plus_cost(g, &o, &j, &m); if (P.ore[g->tier] < o || P.goo < j) return no("材料が足りんぞ。"); if (P.gold < m) return no("お代が足りんぞ。"); P.ore[g->tier] -= o; P.goo -= j; P.gold -= m; g->plus++; return fm("%sになった！", gear_name(g)); }
char *melt(int i) { Gear g; N n; int t; START; if (i >= P.nbag) return no("なにもないぞ。"); g = P.bag[i]; bag_del(i); back_cores(&g); t = g.tier; n = t ? 1 + g.plus / 2 : 0; P.ore[t] += n; if (t) P.ore_seen[t] = 1; P.goo += 2; return n > 0 ? fm("%sの鉱石%ld個とゼリー2個になった。", TIER[t], n) : "ゼリー2個になった。"; }
void back_cores(const Gear *g) { int i; for (i = 0; i < g->n; i++) if (g->l[i]) add_core(g->k[i], g->l[i]); }
char *sell_gear(int i) { Gear g; N v; START; if (i >= P.nbag) return no("なにもないよ。"); g = P.bag[i]; bag_del(i); back_cores(&g); v = sell_rate(gear_price(&g)); P.gold += v; return fm("%sを%ldGで買いとったよ。", gear_name(&g), v); }
int shop_gear(int k, Gear *g) { static const u8 T[6] = {0, 0, 1, 2, 3, 4}; int t = T[P.town[SHOP]], n = t ? 12 : 7; if (g && k < n) gear_new(g, k < 7 ? k : k - 7, k < 7 ? t : t - 1); return n; }
char *buy_gear(const Gear *g) { N c = gear_price(g) * 13 / 10; START; if (P.gold < c) return no("お金が足りないみたい。"); if (P.nbag >= 40) return no("荷物がいっぱいだよ。"); P.gold -= c; bag_add(g); return fm("%s、まいどあり！", gear_name(g)); }
char *buy_item(int i) { N c = ITEM[i].price; START; if (P.gold < c) return no("お金が足りないみたい。"); if (!give_item(i)) return no("かばんがいっぱいだよ。"); P.gold -= c; return fm("%s、まいどあり！", ITEM[i].name); }
N bag_price(void) { static const N V[6] = {200, 600, 1800, 5000, 12000, 30000L}; int k = (int)(P.bag_size - 8) / 2; return P.bag_size >= 8 && k < 6 && !(P.bag_size & 1) ? V[k] : -1; }
char *buy_bag(void) { N c = bag_price(); START; if (c < 0) return no("それがいちばん大きいかばんだよ。"); if (P.gold < c) return no("お金が足りないみたい。"); P.gold -= c; P.bag_size += 2; return fm("かばんに %ld個まで入るようになったよ。", P.bag_size); }
char *brew(int k) { const Recipe *r = &RECIPE[k]; START; if (P.town[PHARM] < r->lv) return no("その調合は、設備がととのってからね。"); if (P.herb[0] < r->h0 || P.herb[1] < r->h1 || P.herb[2] < r->h2 || P.goo < r->goo) return no("材料が足りないわ。"); if (!give_item(r->out)) return no("かばんがいっぱいよ。"); P.herb[0] -= r->h0; P.herb[1] -= r->h1; P.herb[2] -= r->h2; P.goo -= r->goo; return fm("%sができたわ。", ITEM[r->out].name); }
N fuse_cost(int l) { static const N F[5] = {0, 60, 250, 900, 3000}; return F[l]; }
char *fuse(int k, int l) { N c; START; if (l >= 5) return no("これ以上は強くならないわ。"); if (l > P.town[PHARM]) return no("もっと設備がととのわないと無理ね。"); if (P.cores[k][l - 1] < 2) return no("同じ核が2個いるわ。"); c = fuse_cost(l); if (P.gold < c) return no("お代が足りないわ。"); P.gold -= c; P.cores[k][l - 1] -= 2; add_core(k, l + 1); return fm("%sの核Lv%dができたわ。きれいね。", CORE_NAME[k], l + 1); }
char *invest(int p) { int l = P.town[p]; START; if (l >= 5) return no("もうじゅうぶん立派ですよ。"); if (P.gold < UP_GOLD[l] || P.goo < UP_GOO[l] || P.gem < UP_GEM[l]) return no("材料かお金が足りないようです。"); P.gold -= UP_GOLD[l]; P.goo -= UP_GOO[l]; P.gem -= UP_GEM[l]; P.town[p]++; return fm("%sがLv%dになった！ %s", PLACE[p], l + 1, up_text(p, l + 1)); }
char *up_text(int p, int l) {
    static const u8 T[6] = {0, 0, 1, 2, 3, 4}; static char *const G[6] = {"", "", "依頼の数+1 報酬+5%\n★1と★2のシナリオに挑める", "受注できる数+1 報酬+5%\n★3のシナリオに挑める", "依頼の数+1 報酬+5%\n★4のシナリオに挑める", "受注できる数+1 報酬+5%\n★5のシナリオに挑める"};
    switch (p) { case GUILD: return G[l]; case SHOP: return fm("%sの装備と新しい道具", TIER[T[l]]); case SMITH: return fm("%sの装備まで作れる", TIER[SMITH_TIER[l]]); case PHARM: return fm("核をLv%dまで合成・新しい調合", MIN(l + 1, 5)); } return fm("料理が%d品に 宿代が下がる", MIN(l + 1, 6)); }
N inn_price(void) { return (6 + P.lv * 3) * (110 - 10 * P.town[INN]) / 100; }
int inn_sleep(void) { const Derived *d; P.day++; P.sleeps++; absorb(); d = derived(); P.hp = d->maxhp; P.mp = d->maxmp; return new_day(); }
char *eat(int m) { N c, a; START; if (P.meal) return no("もうおなかいっぱいでしょう？ 次は冒険のあとに。"); c = MEAL[m].b; if (P.gold < c) return no("お代が足りないようですよ。"); P.gold -= c; a = derived()->maxhp; P.meal = (u8)(m + 1); P.hp += derived()->maxhp - a; return fm("%sをいただいた。 %s(次の冒険のあいだ)", MEAL[m].a, MEAL[m].c); }
void come_home(void) { P.meal = 0; P.in_dive = 0; clamp_hp(); }
void faint(N *g, N *e) { const Derived *d; *g = P.gold / 10; *e = P.drops / 2; P.gold -= *g; P.drops -= *e; P.faints++; P.meal = 0; P.in_dive = 0; P.day++; new_day(); d = derived(); P.hp = d->maxhp; P.mp = d->maxmp; }
