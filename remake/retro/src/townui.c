/* 町。左に絵、右に一覧 */
#include "ui.h"
enum { WALK, PLACES, QUESTS, REPORT, TITLES, BUYITEM, BUYGEAR, SELL, CRAFT, CRAFTK, PLUS, MELT, BREW, FUSE, MEALS, GATES };
static struct { Scene s; struct { int m, a; Cur c; } st[5]; int n, place; char say[256]; } W;
static const char *const MENU[5][7] = {{"依頼を受ける", "依頼を報告する", "昇級の相談", "称号をえらぶ", "シナリオに挑む", "ギルドを支援する", 0}, {"道具を買う", "装備を買う", "売る", "大きいかばん", "店を支援する", 0}, {"装備を作る", "装備を鍛える", "装備をほどく", "工房を支援する", 0}, {"薬を調合する", "核を合成する", "薬局を支援する", 0}, {"泊まる", "食事をする", "うわさ話を聞く", "宿を支援する", 0}};
static const char *const HELLO[6] = {"いらっしゃいませ！ 今日はどうされますか？", "いらっしゃい！ しっぽはさわらないでね。", "おう、よく来たな。金属はあるか？", "あら、いらっしゃい。核の調子はどう？", "おかえりなさい。お部屋、空いてますよ。", "ひんやりとした風が吹いてくる……。"};
static const char *const RUMOR[16] = {"眠っている敵にはかならず会心が出るそうですよ。", "敵の頭の上のしるし、あれは次にやることなんですって。", "「ためる」を見たら防御。ひるませれば止められるとか。", "プリンスライムは斬るとふえるの。経験値もふえるのよ。", "はがねよりかたいメタルスライムも「かち割り」ならいちころだとか。", "同じ核でも、武器・鎧・お守りで はたらきがちがうそうですよ。", "お守りに核をはめると魔法が使えるんですって。杖なら威力もぐんと上がるとか。", "眠っている敵に触れると先制できるの。うしろから来られると逆ですけど。", "経験は、ひと晩眠らないと身につかないんですよ。", "ギルドのお触れは毎日変わるから、出かける前に見るといいわ。", "とげのある子には槍がいいそうですよ。とどくから。", "きりスライムには霧の核をはめた武器が効くんですって。", "おやつをあげると、おれいに核をくれるの。かわいいでしょう？", "町を支援してくださると、お店の品ぞろえがよくなるんですよ。", "たおした数だけ図鑑がくわしくなって、その相手に強くなれるそうよ。", "いらない装備は鍛冶屋でほどくと鉱石にもどりますよ。"};
static int mlen(void) { int n = 0; while (MENU[W.place][n]) n++; return n; }
int cores_n(void) { int k, l, n = 0; for (k = 0; k < N_CORES; k++) for (l = 0; l < 5; l++) n += P.cores[k][l] > 0; return n; }
int cores_at(int i, int *a, int *b) { int k, l; for (k = 0; k < N_CORES; k++) for (l = 0; l < 5; l++) if (P.cores[k][l] && !i--) { *a = k; *b = l + 1; return P.cores[k][l]; } return 0; }
static Gear *all_at(int k, int *slot) { int i; for (i = 0; i < 3; i++) if (P.worn[i] && !k--) { *slot = i; return &P.equip[i]; } *slot = -1; return k < P.nbag ? &P.bag[k] : 0; }
static int nworn(void) { return P.worn[0] + P.worn[1] + P.worn[2]; }
char *gear_line(const Gear *g) { char *s = fm("%s%ld", gear_stat(g), gear_power(g)); if (g->n) s = fm("%s 核穴%d", s, (int)g->n); if (g->affix) s = fm("%s %s", s, AFFIX[g->affix].b); return s; }
static char *gear_info(const Gear *g) { const Gear *c = &P.equip[gear_slot(g)]; return fm("%s\n%s\n今の装備：%s", gear_line(g), KIND_DESC[g->kind], P.worn[gear_slot(g)] ? fm("%s %s%ld", gear_name(c), gear_stat(c), gear_power(c)) : "なし"); }
static int sold(int k) { int i; for (i = 0; i < N_ITEMS; i++) if (ITEM[i].shop_lv <= P.town[SHOP] && !k--) return i; return -1; }
int owned(int k) { int i; for (i = 0; i < N_ITEMS; i++) if (P.items[i] > 0 && !k--) return i; return -1; }
int nowned(void) { int i, n = 0; for (i = 0; i < N_ITEMS; i++) n += P.items[i] > 0; return n; }
#define ICON(g) spr_id(KIND_ICON[(g)->kind])
int icon_of(int kind) { static int c[7]; static u8 ok; int i; if (!ok) { for (i = 0; i < 7; i++) c[i] = spr_id(KIND_ICON[i]); ok = 1; } return c[kind]; }
static int nrows(int m) { int i, n = 0; switch (m) { case WALK: return 6; case PLACES: return mlen(); case QUESTS: return P.nq; case REPORT: return quest_taken(); case TITLES: return N_TITLES + P.nmedal; case BUYITEM: for (i = 0; i < N_ITEMS; i++) n += ITEM[i].shop_lv <= P.town[SHOP]; return n; case BUYGEAR: return shop_gear(0, 0); case SELL: return P.nbag + nowned() + (P.goo > 0) + (P.gem > 0); case CRAFT: case CRAFTK: return 7; case PLUS: return nworn() + P.nbag; case MELT: return P.nbag; case BREW: return N_RECIPE; case FUSE: return cores_n(); case MEALS: return MIN(1 + P.town[INN], N_MEAL); } return N_DUNGEONS; }
static void row(void *me, int k, Row *r) {
    int m = *(int *)me, a = ((int *)me)[1], i, l, n; Gear g; const Gear *p; N x, y, z; const Quest *q; const Recipe *c;
    switch (m) {
    case WALK: r->text = PLACE[k]; if (k < 5) r->right = fm("Lv%d", (int)P.town[k]); if (!k) r->mark = quest_any_done() || rank_ready() || waiting(); break;
    case PLACES: r->text = MENU[W.place][k]; if (!MENU[W.place][k + 1]) { r->off = P.town[W.place] >= 5; break; } if (W.place == GUILD) { if (k == 1) r->mark = (u8)quest_any_done(); if (k == 2) r->mark = (u8)rank_ready(); if (k == 4) r->right = P.run ? "挑戦中" : P.rank < MIN_RANK ? "C級から" : "", r->mark = (u8)waiting(); } if (W.place == INN && !k) r->right = fm("%ldG", inn_price()); if (W.place == SHOP && k == 3) { x = bag_price(); if (x >= 0) r->right = fm("%ldG", x); else r->off = 1; } break;
    case QUESTS: q = &P.quests[k]; r->text = q_title(q); r->icon = S_quest; r->right = q->taken ? "受注中" : fm("%ldG", q->gold); r->mark = q->taken; break;
    case REPORT: q = &P.quests[quest_nth(k)]; r->text = q_title(q); r->icon = S_quest; r->mark = (u8)q_done(q); r->off = !r->mark; r->right = r->mark ? "達成！" : fm("%ld/%ld", MIN(q_have(q), q->n), q->n); break;
    case TITLES: if (k < N_TITLES) r->text = P.titles[k] ? TITLE[k].a : "？？？", r->off = !P.titles[k], r->mark = !worn_medal() && P.title == k; else r->text = P.medals[k - N_TITLES]->aname, r->icon = S_gem, r->mark = P.wear == k - N_TITLES + 1; break;
    case BUYITEM: i = sold(k); r->text = ITEM[i].name; r->right = fm("%ldG", ITEM[i].price); r->off = P.gold < ITEM[i].price; break; case BUYGEAR: shop_gear(k, &g); x = gear_price(&g) * 13 / 10; r->text = gear_name(&g); r->icon = icon_of(g.kind); r->right = fm("%ldG", x); r->off = P.gold < x; break;
    case SELL: if (k < P.nbag) { p = &P.bag[k]; r->text = gear_name(p); r->icon = icon_of(p->kind); r->right = fm("%ldG", sell_rate(gear_price(p))); break; } k -= P.nbag; if ((i = owned(k)) >= 0) { r->text = fm("%s×%ld", ITEM[i].name, P.items[i]); r->icon = S_tool; r->right = fm("%ldG", sell_rate(ITEM[i].price)); break; } if (k == nowned() && P.goo > 0) r->text = fm("ゼリー×%ld", P.goo), r->icon = S_goo, r->right = fm("%ldG", sell_rate(9)); else r->text = fm("宝石×%ld", P.gem), r->icon = S_gem, r->right = fm("%ldG", sell_rate(1500)); break;
    case CRAFT: craft_cost(++k, &x, &y, &z); r->text = fm("%sの装備", TIER[k]); r->icon = S_ore; r->right = fm("鉱石%ld", P.ore[k]); r->off = k > SMITH_TIER[P.town[SMITH]] || P.ore[k] < x; break; case CRAFTK: gear_new(&g, k, a); r->text = gear_name(&g); r->icon = icon_of(k); r->right = fm("%s%ld", gear_stat(&g), gear_power(&g)); break;
    case PLUS: p = all_at(k, &i); r->text = gear_name(p); r->icon = icon_of(p->kind); r->right = i >= 0 ? "装備中" : ""; r->off = p->plus >= 5; break; case MELT: p = &P.bag[k]; r->text = gear_name(p); r->icon = icon_of(p->kind); break;
    case BREW: c = &RECIPE[k]; r->text = ITEM[c->out].name; r->icon = S_potion; r->right = fm("所持%ld", P.items[c->out]); r->off = P.town[PHARM] < c->lv || P.herb[0] < c->h0 || P.herb[1] < c->h1 || P.herb[2] < c->h2 || P.goo < c->goo; break;
    case FUSE: n = cores_at(k, &i, &l); r->text = fm("%sの核Lv%d", CORE_NAME[i], l); r->icon = S_core; r->right = fm("×%d", n); r->off = n < 2 || l >= 5 || l > P.town[PHARM]; break; case MEALS: r->text = MEAL[k].a; r->right = fm("%ldG", MEAL[k].b); r->off = P.gold < MEAL[k].b || P.meal; break;
    default: if (dungeon_open(k)) r->text = DUNGEON[k].name, r->right = k < 7 && P.boss[k] > 0 ? "★" : "", r->mark = P.omens[k] > 0; else r->text = "？？？", r->right = fm("%s級から", RANK[DUNGEON[k].rank]), r->off = 1; } }
static const char *info(int m, int a, int k) {
    static const char *const G[6] = {"依頼を受けたり、報告したりする場所。", "道具や初歩の装備を売っている。", "鉱石から武器や防具を作ってくれる。", "薬草を調合し、核を合成してくれる。", "眠ると経験が身につき、一日が進む。", "支度ができたら、もぐろう。"}; int i, l; N x, y, z; Gear g; const Gear *p; const Quest *q; const Recipe *c; char *s;
    switch (m) {
    case WALK: return k == GUILD && quest_any_done() ? "達成した依頼を報告しよう。" : G[k];
    case PLACES: if (!MENU[W.place][k + 1]) { l = P.town[W.place]; if (l >= 5) return "これ以上ないほど立派になった！"; return fm("Lv%d→%d：%s\n費用 %ldG ゼリー%ld%s", l, l + 1, up_text(W.place, l + 1), UP_GOLD[l], UP_GOO[l], UP_GEM[l] > 0 ? fm(" 宝石%ld", UP_GEM[l]) : ""); }
        if (W.place == GUILD && k == 2) { if (!rank_req(P.rank, &x, &i)) return "最高ランクの冒険者です！"; return fm("%s級への条件：ポイント%ld/%ld%s", RANK[P.rank + 1], P.gp, x, i >= 0 ? fm("\n%sのぬしに勝つ%s", DUNGEON[i].name, P.boss[i] > 0 ? "(済)" : "") : ""); }
        if (W.place == INN && !k && P.drops > 0) return fm("経験のしずく%ldが身につきます。\n(いまLv%ld つぎまで%ld)", P.drops, P.lv, MAX(exp_need(P.lv) - P.exp, 0)); return W.say[0] ? W.say : HELLO[W.place];
    case QUESTS: if (k >= P.nq) return ""; q = &P.quests[k]; return fm("%s「%s」\n%s\n期限 あと%ld日  報酬 %s  +%ldpt", q_client(q), q_flavor(q), q_goal(q), q->limit - P.day, q_reward(q), q->gp);
    case REPORT: i = quest_nth(k); if (i < 0) return "受けている依頼はありません。"; q = &P.quests[i]; return fm("%s\n期限 あと%ld日  報酬 %s", q_goal(q), q->limit - P.day, q_reward(q));
    case TITLES: if (k >= N_TITLES) { const Medal *d = P.medals[k - N_TITLES]; return fm("条件：シナリオ「%s」をクリア\n効果：%s", d->title, award_text(&d->award)); } return fm("条件：%s\n効果：%s", TITLE[k].b, P.titles[k] ? TITLE[k].c : "？？？");
    case BUYITEM: i = sold(k); return fm("%s\n所持 %ld個  かばん %ld/%ld", ITEM[i].desc, P.items[i], item_count(), P.bag_size); case BUYGEAR: shop_gear(k, &g); return gear_info(&g); case SELL: return k < P.nbag ? gear_info(&P.bag[k]) : "売っても核は手もとにもどります。\n鉱石と核は売れません。";
    case CRAFT: craft_cost(++k, &x, &y, &z); if (k > SMITH_TIER[P.town[SMITH]]) return "その金属は まだうちの炉では溶かせん。工房を支援してくれ。"; return fm("%sの鉱石%ld/%ld  ゼリー%ld/%ld\n手間賃 %ldG", TIER[k], P.ore[k], x, P.goo, y, z); case CRAFTK: gear_new(&g, k, a); return gear_info(&g);
    case PLUS: p = all_at(k, &i); if (!p) return "鍛える装備がない。"; if (p->plus >= 5) return "最高の出来だ。"; plus_cost(p, &x, &y, &z); g = *p; g.plus++; return fm("%s %ld→%ld\n%sの鉱石%ld/%ld  ゼリー%ld/%ld  %ldG", gear_stat(p), gear_power(p), gear_power(&g), TIER[p->tier], P.ore[p->tier], x, P.goo, y, z);
    case MELT: return k < P.nbag ? fm("%s\nほどくと鉱石にもどる。核は返ってくる。", gear_line(&P.bag[k])) : "ほどく装備がない。";
    case BREW: c = &RECIPE[k]; if (P.town[PHARM] < c->lv) return "まだ作れないの。設備をととのえてくれたらね。"; s = fm("%s\n", ITEM[c->out].desc); if (c->h0) s = fm("%s薬草%ld/%ld ", s, P.herb[0], c->h0); if (c->h1) s = fm("%s解毒草%ld/%ld ", s, P.herb[1], c->h1); if (c->h2) s = fm("%s魔力草%ld/%ld ", s, P.herb[2], c->h2); if (c->goo) s = fm("%sゼリー%ld/%ld ", s, P.goo, c->goo); return s;
    case FUSE: if (!cores_at(k, &i, &l)) return "核を持っていないわ。スライムがたまに落とすの。"; if (l >= 5) return "これが核のいちばん美しい姿よ。"; return fm("2個→Lv%d (%ldG) Lv%dの効果\n武器:%s\n鎧:%s", l + 1, fuse_cost(l), l + 1, core_effect(i, l + 1, 0), core_effect(i, l + 1, 1)); case MEALS: return fm("%s\n次の冒険のあいだ効果がつづきます。", MEAL[k].c); }
    if (!dungeon_open(k)) return "まだ立ち入りを許されていない。"; { const Dungeon *d = &DUNGEON[k]; const S2 *o = &OMEN[P.omens[k]]; return fm("%s\n%s  推奨Lv%ld〜\n今日のお触れ「%s」%s", d->desc, k == 7 ? fm("最深%ld階", P.abyss) : fm("全%ld階", d->floors), d->lv, o->a, o->b); } }

static void setsay(const char *s) { scpy(W.say, s, sizeof W.say); }
static int result(const char *r, int ok_se) { Msg *m; if (terr) { se(E_no); setsay(r); return STAY; } se(ok_se); setsay(r); m = msg_add(msg(), r); if (titles_pages(m)) return msg_push(m); m->s.fin(&m->s); return STAY; }
static int open_(int m, int a) { se(E_ok); W.say[0] = 0; W.st[W.n].m = m; W.st[W.n].a = a; W.st[W.n].c.i = W.st[W.n].c.top = 0; W.n++; return STAY; }
static int cancel_act(int a) { if (a == 1) quest_del(tmp); return POP; }
static int wear_act(int a) { if (!a) equip(P.nbag - 1); return POP; }
static int craft_act(int a) { Msg *m = msg(); if (!a) equip(P.nbag - 1); if (titles_pages(m)) return g_to(&m->s); m->s.fin(&m->s); return POP; }
static int leave_act(int k) { if (k == 1) { game_save(); return g_reset_to(title_new()); } return POP; }
/* 眠ったあとのレベルアップを順に出す */
static int later_tick(Scene *s) { (void)s; return P.pending_lv > 0 ? g_to(level_new()) : POP; } static void later_draw(Scene *s) { (void)s; } static Scene Later = {later_tick, later_draw, 0, 1};
static int act(int m, int a, int k) {
    char *r; Msg *v; int i, l; Gear g; N x, y, z;
    switch (m) {
    case WALK: W.place = k; if (k == GATE) return open_(GATES, 0); open_(PLACES, 0); on_visit(k); if (k == GUILD) tell_posted(); return STAY;
    case PLACES: if (!MENU[W.place][k + 1]) { r = invest(W.place); i = terr; if (!i && W.place == GUILD) tell_posted(); terr = i; return result(r, E_rank); }
        switch (W.place) {
        case GUILD: if (k == 0) return open_(QUESTS, 0); if (k == 1) return open_(REPORT, 0); if (k == 3) return open_(TITLES, 0); if (k == 4) { se(E_ok); return g_push(P.run ? story_new(1) : board_new()); } if (!rank_ready()) { se(E_no); return STAY; } P.rank++; se(E_rank); v = msg_add(msg(), fm("昇級おめでとうございます！ きょうから%s級冒険者です。", RANK[P.rank])); for (i = 0; i < N_DUNGEONS; i++) if (DUNGEON[i].rank == P.rank) msg_add(v, fm("「%s」に入れるようになりました。\n%s", DUNGEON[i].name, DUNGEON[i].desc)); return msg_push(v);
        case SHOP: if (k < 3) return open_(k == 0 ? BUYITEM : k == 1 ? BUYGEAR : SELL, 0); return result(buy_bag(), E_buy); case SMITH: return open_(k == 0 ? CRAFT : k == 1 ? PLUS : MELT, 0); case PHARM: return open_(k ? FUSE : BREW, 0); }
        if (k == 0) { P.gold = MAX(P.gold - inn_price(), 0); l = inn_sleep(); se(E_heal); fade = 12; v = msg_add(msg(), fm("%ld日目の朝。よく眠れた。 HPとMPが全回復した。", P.day)); if (l) msg_add(v, fm("期限のすぎた依頼が%d件 取り下げられた。まあ、そんな日もある。", l)); titles_pages(v); if (P.pending_lv > 0) v->then = &Later; game_save(); return msg_push(v); }
        if (k == 1) return open_(MEALS, 0); se(E_ok); { const char *q[24]; l = rumors(q, 24); if (l && pct(60)) setsay(q[(int)below(l)]); else setsay(RUMOR[(int)below(16)]); } return STAY;
    case QUESTS: if (k >= P.nq) return STAY; if (P.quests[k].taken) { tmp = k; se(E_ok); return ask("この依頼を取り消しますか？ とくに罰はありません。", "やめる", "取り消す", cancel_act); } if (quest_taken() >= quest_cap()) { se(E_no); return say_one(fm("一度に受けられるのは%d件までです。", quest_cap())); } P.quests[k].taken = 1; se(E_quest); return STAY;
    case REPORT: i = quest_nth(k); if (i < 0) return STAY; if (!q_done(&P.quests[i])) { se(E_no); return STAY; } v = msg_add(msg(), quest_report(i)); se(E_quest); if (rank_ready()) msg_add(v, "昇級の条件がそろいました！「昇級の相談」へどうぞ。"); titles_pages(v); game_save(); return msg_push(v);
    case TITLES: if (k >= N_TITLES) P.wear = k - N_TITLES + 1; else if (P.titles[k]) P.title = (u8)k, P.wear = 0; else { se(E_no); return STAY; } clamp_hp(); se(E_ok); return STAY;
    case BUYITEM: r = buy_item(sold(k)); i = terr; l = result(r, E_buy); return i ? say_one(r) : l;
    case BUYGEAR: shop_gear(k, &g); r = buy_gear(&g); if (terr) { se(E_no); return say_one(r); } se(E_buy); return ask(fm("%sを買った。すぐに装備しますか？", gear_name(&g)), "装備する", "あとで", wear_act);
    case SELL: if (k < P.nbag) return result(sell_gear(k), E_buy); k -= P.nbag; if ((i = owned(k)) >= 0) P.items[i]--, x = sell_rate(ITEM[i].price); else if (k == nowned() && P.goo > 0) P.goo--, x = sell_rate(9); else P.gem--, x = sell_rate(1500); P.gold += x; se(E_buy); return STAY;
    case CRAFT: craft_cost(++k, &x, &y, &z); if (k > SMITH_TIER[P.town[SMITH]] || P.ore[k] < x) { se(E_no); return STAY; } return open_(CRAFTK, k); case CRAFTK: r = craft(k, a); if (terr) { se(E_no); return say_one(r); } se(E_forge); return ask(fm("%sができたぞ！ すぐに装備するか？", gear_name(&P.bag[P.nbag - 1])), "装備する", "あとで", craft_act);
    case PLUS: if (!all_at(k, &i)) return STAY; r = strengthen(i, k - nworn()); i = terr; l = result(r, E_forge); return i ? say_one(r) : l; case MELT: r = melt(k); se(E_hit); return say_one(r); case BREW: r = brew(k); if (terr) { se(E_no); return say_one(r); } se(E_heal); return STAY;
    case FUSE: if (!cores_at(k, &i, &l)) return STAY; r = fuse(i, l); if (terr) { se(E_no); return say_one(r); } se(E_magic); v = msg_add(msg(), r); titles_pages(v); return msg_push(v); case MEALS: r = eat(k); se(terr ? E_no : E_heal); return say_one(r); }
    if (!dungeon_open(k)) { se(E_no); return STAY; } if (!P.worn[0]) { se(E_no); return say_one("武器を持っていない。雑貨店で買って、装備してから出かけよう。"); } se(E_stairs); P.in_dive = 1; game_save(); dive_new(k); return g_reset_to(field_new()); }
/* 絵はディスクから読むので、町を歩いているあいだは前の絵のままにして、入った所の絵だけを読む。
   入ったら「入ります」と出し(wait_ = 1)、次のコマで絵を読んで、隠れているページに一覧ごと描いておく(2)。
   それから暗くしていき(3)、ページを切り替えて明るくする。暗くなるまでキーは受けない。明るくなるまでは描き直さず、つかえないようにする */
static int shownp = -1; static u8 wait_, lit; static u32 waitt;
static int tw_tick(Scene *s) {
    int m, i, k, a; Cur *c; (void)s; song = M_town; if (!exact && shownp >= 0 && W.st[W.n - 1].m != WALK && (wait_ || W.place != shownp)) return STAY; if (take_news()) { se(E_quest); return msg_push(msg_news()); } if (ON(K_MENU)) { se(E_ok); return g_push(menu_new()); } m = W.st[W.n - 1].m; a = W.st[W.n - 1].a; c = &W.st[W.n - 1].c; i = c->i; k = cur_step(c, nrows(m), 11); if (c->i != i) W.say[0] = 0; if (m == WALK) W.place = c->i;
    if (k >= 0) return act(m, a, k); if (k == BACK) { W.say[0] = 0; if (W.n > 1) { W.n--; if (W.n == 1) game_save(); return STAY; } return ask("題名の画面にもどりますか？(記録は残ります)", "やめる", "もどる", leave_act); } return STAY; }
static void tw_draw(Scene *s) {
    static const char *const H[16] = {"町を歩く", "", "依頼を受ける", "報告", "称号", "買う", "買う", "売る", "作る", "作る", "鍛える", "ほどく", "調合", "核の合成", "食事", "どこへ行く？"}; static int pics[6]; static u8 ok; int q = W.n - 1, m = W.st[q].m, in = 0, n, h, small, lh, k, p; const char *t; Line l[MAXL]; const Cur *c; (void)s; if (!ok) { for (ok = 1, k = 0; k < 6; k++) for (p = 0; p < N_PIC; p++) { static const char *const PN[N_PIC] = {"battle", "dungeon", "guild", "hotel", "pharmacy", "rip", "shop", "smith", "title"}; if (!scmp(PN[p], PLACE_PIC[k])) pics[k] = p; } }
    p = W.place; if (!exact && shownp >= 0) {
        if (m == WALK) p = shownp, wait_ = 0;
        else if (p != shownp) { if (!wait_) in = wait_ = 1, p = shownp; else if (wait_ == 1) wait_ = 2, waitt = lit = 0, g_hold(2); else if (wait_ == 2) { if (!waitt) waitt = T; fade = (int)MIN(T - waitt, 12); if (fade == 12) wait_ = 3; d_picpal(pics[shownp]); g_hold(1); return; } else fade = 12, wait_ = 0, lit = 1, waitt = T, shownp = p; }
        if (lit && T != waitt) { if (T - waitt < 16) { d_picpal(pics[shownp]); g_hold(1); return; } lit = 0; } }
    if (wait_ != 2) shownp = p; if (in) q = 0, m = WALK; c = &W.st[q].c; d_picpal(pics[p]); d_pic(pics[p]);
    t = in ? fm(W.place == GATE ? "%sへ向かいます……" : "%sに入ります……", PLACE[W.place]) : info(m, W.st[q].a, c->i); n = wrap(t, 46, l); small = n > 4; if (small) n = wrap(t, 62, l); lh = small ? 15 : 19; h = MAX(24 + lh * n, 66); d_win(4, 396 - h, 392, h); for (k = 0; k < n; k++) if (small) d_text12(16, 396 - h + 13 + k * lh, lstr(&l[k]), 4); else d_text(16, 396 - h + 13 + k * lh, lstr(&l[k]), 4);
    d_rect(400, 0, 240, 400, 0); d_win(400, 0, 240, 62); d_text(412, 11, fm("%ld日目", P.day), 4); d_spr(S_coin, 510, 10); d_textr(628, 11, fm("%ldG", P.gold), 8); d_text12(412, 34, fm("%ldpt  依頼%d/%d  かばん%ld/%ld", P.gp, quest_taken(), quest_cap(), item_count(), P.bag_size), 4);
    d_win(400, 62, 240, 236); d_title(412, 66, m == PLACES ? PLACE[W.place] : H[m]); n = nrows(m); if (!n) d_text(416, 100, "なにもありません。", 2); list(408, 90, 220, 11, n, row, &W.st[q].m, c, 1); d_win(400, 298, 240, 102); status_panel(412, 309); d_text12(412, 366, fm("経験 %ld/%ld  しずく %ld", P.exp, exp_need(P.lv), P.drops), 4); d_text12(412, 381, fm("称号 %s", title_name()), 8); d_text12(570, 381, "S:手帳", 2); }
Scene *town_new(int place) { mset(&W, 0, sizeof W); W.s.tick = tw_tick; W.s.draw = tw_draw; W.n = 1; W.place = place; W.st[0].c.i = place; shownp = -1; return &W.s; }
