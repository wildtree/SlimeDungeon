/* 冒険者。player.rs と一対一 */
#include "game.h"
Player P;
void gear_new(Gear *g, int kind, int tier) { mset(g, 0, sizeof *g); g->kind = (u8)kind; g->tier = (u8)tier; g->n = (u8)(kind == CHARM ? CSOCK : WSOCK)[tier]; }
char *gear_name(const Gear *g) { char *s = fm("%s%sの%s", AFFIX[g->affix].a, TIER[g->tier], KIND[g->kind]); return g->plus ? fm("%s+%d", s, g->plus) : s; }
int gear_slot(const Gear *g) { return g->kind == ARMOR ? 1 : g->kind == CHARM ? 2 : 0; }
N gear_power(const Gear *g) { N b = (g->kind == ARMOR ? ADEF : g->kind == CHARM ? CMAG : WATK)[g->tier]; return b + (b * 8 * g->plus + 99) / 100; }
const char *gear_stat(const Gear *g) { return g->kind == ARMOR ? "防御" : g->kind == CHARM ? "魔力" : "攻撃"; }
N gear_price(const Gear *g) { return GEAR_PRICE[g->tier] * (100 + 25 * g->plus + (g->affix ? 40 : 0)) / 100; }
N spell_cost(int k, int lv) { N b = SPELL[k].mp; return b ? b + (lv - 1) * (1 + b / 4) : 0; }

/* 核の効き目の文。%d に数を入れる。{武器, 鎧} */
char *core_effect(int k, int lv, int slot) {
    int l = lv, w = slot == 0; if (slot == 2) return fm("魔法「%s」(MP%ld)", SPELL[k].name, spell_cost(k, lv));
    switch (k * 2 + !w) {
    case GREEN * 2: return fm("与ダメージの%d%%を吸収", l * 2 + 1); case GREEN * 2 + 1: return fm("最大HP+%d", 6 * l * MAX(l, 2));
    case BLUE * 2: return fm("水属性の武器(弱点+%d%%)", 10 * l); case BLUE * 2 + 1: return fm("水耐性%d%%", 20 + l * 10); case RED * 2: return fm("火属性の武器(弱点+%d%%)", 10 * l); case RED * 2 + 1: return fm("火耐性%d%%", 20 + l * 10);
    case YELLOW * 2: return fm("雷属性の武器(弱点+%d%%)", 10 * l); case YELLOW * 2 + 1: return fm("雷耐性%d%%", 20 + l * 10); case SOIL * 2: return fm("土属性の武器(弱点+%d%%)", 10 * l); case SOIL * 2 + 1: return fm("土耐性%d%%", 20 + l * 10);
    case POISON * 2: return fm("%d%%で毒を与える", 15 * l); case POISON * 2 + 1: return fm("毒を%d%%で防ぐ", MIN(40 + 15 * l, 100)); case PUDDING * 2: return fm("%d%%で追加攻撃", 5 * l); case PUDDING * 2 + 1: return fm("回復量+%d%%", 12 * l);
    case RUBBER * 2: return fm("%d%%でひるませる", 5 * l); case RUBBER * 2 + 1: return fm("物理被害-%d%%", 4 * l); case SPIKE * 2: return fm("会心+%d%%", 4 * l); case SPIKE * 2 + 1: return fm("攻撃を%d%%返す", 12 * l);
    case SLEEPY * 2: return fm("%d%%で眠らせる", 5 * l); case SLEEPY * 2 + 1: return fm("眠り・しびれを%d%%防ぐ", MIN(40 + 15 * l, 100)); case MIST * 2: return fm("霧も斬れる 威力+%d%%", 3 * l); case MIST * 2 + 1: return fm("回避+%d%%", 3 * l);
    case ICE * 2: return fm("%d%%で凍らせる", 4 * l); case ICE * 2 + 1: return fm("魔法被害-%d%%", 4 * l); case HEALER * 2: return fm("戦闘後HP%d%%回復", 4 * l); case HEALER * 2 + 1: return fm("毎ターンHP%d%%回復", l + 1);
    case GOLD * 2: return fm("お金+%d%%", 15 * l); case GOLD * 2 + 1: return fm("宝の落ちる率+%d%%", 6 * l); case BOMB * 2: return fm("攻撃の%d%%が他の敵にも", 12 * l); case BOMB * 2 + 1: return fm("爆発被害-%d%%", MIN(40 + 12 * l, 100));
    case MIMIC * 2: return fm("%d%%で素材を盗む", 6 * l); case MIMIC * 2 + 1: return fm("経験値+%d%%", 4 * l); case MAGE * 2: return fm("攻撃するとMP+%d", l); case MAGE * 2 + 1: return fm("最大MP+%d", 6 * l);
    case KNIGHT * 2: return fm("攻撃+%d%%", 4 * l); case KNIGHT * 2 + 1: return fm("防御+%d%%", 5 * l); case MIRROR * 2: return fm("魔力+%d%%", 6 * l); case MIRROR * 2 + 1: return fm("%d%%で魔法を反射", 7 * l); }
    return w ? fm("ぬし以外を%d%%で即死", 2 * l) : fm("敵に気づかれにくい(%d)", l); }

N exp_need(N l) { return 14 + l * 10 + l * l * 3 + l * l * l / 4; }
N mastery_need(N l) { return 12 * l * l + 8 * l; }
N mastery_lv(N p) { N l = 1; while (l < 10 && p >= mastery_need(l)) l++; return l; }
const N RESEARCH[5] = {1, 5, 15, 40, 100};
void player_clear(void) { int i; if (P.run) { scn_free(&P.run->s); mem_free(P.run->raw); mem_free(P.run); } for (i = 0; i < P.nmedal; i++) medal_free(P.medals[i]); for (i = 0; i < P.nnews; i++) mem_free(P.news[i]); mset(&P, 0, sizeof P); }
void player_new(const char *name, int girl, int hard, u32 s) {
    u32 keepseed = seed; const Derived *d; player_clear(); rseed(s); scpy(P.name, name, sizeof P.name); P.girl = (u8)girl; P.hard = (u8)hard; P.lv = 1; P.base_hp = 34 + below(5); P.base_mp = 10 + below(3); P.st = 4 + below(3); P.te = 4 + below(3); P.sp = 4 + below(3); P.wi = 4 + below(3); P.gold = 120; P.day = 1;
    P.worn[1] = P.worn[2] = 1; gear_new(&P.equip[1], ARMOR, 0); gear_new(&P.equip[2], CHARM, 0); P.bag_size = 8; mset(P.town, 1, 5); P.seed = rnext(); P.titles[0] = 1; P.items[POTION] = 3; P.items[RETURN] = 1; P.equip[2].k[0] = GREEN; P.equip[2].l[0] = 1; P.core_seen[0] = 1;
    d = derived(); P.hp = d->maxhp; P.mp = d->maxmp; seed = keepseed; }
Medal *worn_medal(void) { return P.wear > 0 && P.wear <= P.nmedal ? P.medals[P.wear - 1] : 0; }
const char *title_name(void) { Medal *m = worn_medal(); return m ? m->aname : TITLE[P.title].a; }
int has(int k) { int i; for (i = 0; i < P.np; i++) if (P.perks[i] == k) return 1; return 0; }
int weapon(void) { return P.worn[0] ? P.equip[0].kind : SWORD; }
N wlv(void) { return mastery_lv(P.mastery[weapon()]); }
int stars(int s) { int i, n = 0; for (i = 0; i < 5; i++) n += P.kills[s] >= RESEARCH[i]; return n; }
N item_count(void) { N n = 0; int i; for (i = 0; i < N_ITEMS; i++) n += P.items[i]; return n; }
N total_kills(void) { N n = 0; int i; for (i = 0; i < N_SPECIES; i++) n += P.kills[i]; return n; }
int seen_species(void) { int i, n = 0; for (i = 0; i < N_SPECIES; i++) n += P.kills[i] > 0; return n; }
int spells(u8 *k, u8 *l) { int i, j, n = 0; const Gear *g = &P.equip[2]; if (!P.worn[2]) return 0; for (i = 0; i < g->n; i++) if (g->l[i]) { for (j = 0; j < n; j++) if (k[j] == g->k[i]) break; if (j < n) { if (g->l[i] > l[j]) l[j] = g->l[i]; } else k[n] = g->k[i], l[n++] = g->l[i]; } return n; }
int techs(int *v) { int i, n = 0; N l; if (!P.worn[0]) return 0; l = wlv(); for (i = 0; i < 3; i++) if (l >= TECH_LV[i]) v[n++] = i; return n; }
void add_core(int k, int lv) { u8 *c = &P.cores[k][lv - 1]; P.core_seen[k] = 1; if (*c < 99) ++*c; }
int dungeon_open(int d) { return P.rank >= DUNGEON[d].rank && (d < 7 || P.boss[6] > 0); }
int bag_add(const Gear *g) { if (P.nbag >= BAG_MAX) return 0; P.bag[P.nbag++] = *g; return 1; }
void bag_del(int i) { P.nbag--; for (; i < P.nbag; i++) P.bag[i] = P.bag[i + 1]; }

static const u8 EL[5] = {0, WATER, FIRE, BOLT, EARTH};
static void core_mod(Mods *m, int k, N l, int w) {
    switch (k) {
    case GREEN: if (w) m->leech += 2 * l + 1; else m->hp_flat += 6 * l * MAX(l, 2); break;
    case BLUE: case RED: case YELLOW: case SOIL: if (w) { if (!m->elem || m->elem == EL[k]) m->elem = EL[k], m->elem_pw += 10 * l; } else m->res[EL[k]] += 20 + 10 * l; break;
    case POISON: if (w) m->poison += 15 * l; else m->res_poison += 40 + 15 * l; break; case PUDDING: if (w) m->twice += 5 * l; else m->heal += 12 * l; break; case RUBBER: if (w) m->stun += 5 * l; else m->phys_res += 4 * l; break;
    case SPIKE: if (w) m->crit += 4 * l; else m->thorns += 12 * l; break; case SLEEPY: if (w) m->sleep += 5 * l; else m->res_ail += 40 + 15 * l; break; case MIST: if (w) m->mist = 1, m->atk += 3 * l; else m->eva += 3 * l; break;
    case ICE: if (w) m->freeze += 4 * l; else m->mag_res += 4 * l; break; case HEALER: if (w) m->after += 4 * l; else m->regen += l + 1; break; case GOLD: if (w) m->gold += 15 * l; else m->drop += 6 * l; break;
    case BOMB: if (w) m->splash += 12 * l; else m->boom_res += 40 + 12 * l; break; case MIMIC: if (w) m->steal += 6 * l; else m->exp += 4 * l; break; case MAGE: if (w) m->mp_hit += l; else m->mp_flat += 6 * l; break;
    case KNIGHT: if (w) m->atk += 4 * l; else m->def += 5 * l; break; case MIRROR: if (w) m->mag += 6 * l; else m->reflect += 7 * l; break; default: if (w) m->death += 2 * l; else m->stealth += l; } }
static void all5(Mods *m, N v) { m->hp += v; m->mp += v; m->atk += v; m->def += v; m->mag += v; }
static void sum_mods(Mods *m) {
    int s, i; Medal *w = worn_medal(); mset(m, 0, sizeof *m);
    for (s = 0; s < 3; s++) if (P.worn[s]) { const Gear *g = &P.equip[s];
        switch (g->affix) { case 1: m->crit += 8; break; case 2: m->atk += 12; m->spd -= 3; break; case 3: m->spd += 4; break; case 4: m->gold += 30; break; case 5: m->exp += 15; break; case 6: m->hp += 12; break; case 7: m->mag += 12; break; case 8: m->core += 30; break; case 9: m->thorns += 15; break; case 10: m->leech += 5; break; case 11: m->stealth += 2; break; case 12: m->def += 12; }
        if (s < 2) for (i = 0; i < g->n; i++) if (g->l[i]) core_mod(m, g->k[i], g->l[i], s == 0); }
    for (i = 0; i < P.np; i++) switch (P.perks[i]) { case 0: m->heal += 50; break; case 1: m->sight += 2; break; case 2: m->stealth += 2; break; case 3: m->twice += 15; break; case 5: m->mp_kill += 2; break; case 7: m->drop += 25; break; case 8: m->sell += 30; break; case 10: m->crit += 10; break; case 11: m->weak += 25; break; case 13: m->core += 50; }
    if (w) award_apply(&w->award, m);
    else switch (P.title) { case 0: m->hp += 3; break; case 1: m->atk += 3; break; case 2: m->atk += 8; break; case 3: m->exp += 5; break; case 4: m->exp += 15; break; case 5: m->gold += 10; break; case 6: m->gold += 30; break; case 7: m->crit += 8; break; case 8: case 9: m->atk += 8; break; case 10: m->spd += 6; break; case 11: m->mag += 10; break; case 12: m->drop += 20; break; case 13: m->def += 8; break; case 14: m->core += 25; break; case 15: m->core += 15; break; case 16: m->res[1] += 25; break; case 17: m->hp += 10; break; case 18: m->def += 6; break; case 19: all5(m, 5); break; case 20: all5(m, 8); break; case 21: m->sell += 20; break; case 22: m->gold += 20; break; case 23: m->sight += 1; break; case 24: m->mp += 10; break; case 25: m->hp += 8; }
    switch (P.meal) { case 1: m->hp += 15; break; case 2: m->atk += 12; break; case 3: m->mag += 12; break; case 4: m->gold += 40; m->drop += 15; break; case 5: m->regen += 2; break; case 6: m->hp += 12; m->atk += 12; m->mag += 12; m->exp += 15; } }
static Derived dd;
const Mods *mods(void) { return &derived()->m; }
const Derived *derived(void) {
    Mods *m = &dd.m; N wp, ml, mag, p1, p2; int w = weapon(); sum_mods(m); wp = P.worn[0] ? gear_power(&P.equip[0]) : 0; p1 = P.worn[1] ? gear_power(&P.equip[1]) : 0; p2 = P.worn[2] ? gear_power(&P.equip[2]) : 0; wp = MAX(wp, 2); ml = wlv();
    dd.atk = (wp + P.st) * (100 + m->atk + (ml - 1) * 3) / 100; mag = P.wi + p2; if (w == STAFF && P.worn[0]) { mag += wp * 70 / 100; mag = mag * (100 + (ml - 1) * 3) / 100; }
    dd.maxhp = MAX((P.base_hp + m->hp_flat) * (100 + m->hp) / 100, 1); dd.maxmp = MAX((P.base_mp + m->mp_flat) * (100 + m->mp) / 100, 0); dd.def = (p1 + P.lv / 3) * (100 + m->def) / 100; dd.mag = mag * (100 + m->mag) / 100; dd.spd = MAX(P.sp + m->spd, 1);
    dd.crit = 4 + P.te / 2 + m->crit + (w == SWORD ? 6 : 0); dd.eva = MIN(2 + P.te / 5 + m->eva, 50); return &dd; }
void clamp_hp(void) { const Derived *d = derived(); P.hp = MIN(P.hp, d->maxhp); P.mp = MIN(P.mp, d->maxmp); }
N heal(N n) { const Derived *d = derived(); N o = P.hp; n = n * (100 + d->m.heal) / 100; P.hp = MIN(P.hp + n, d->maxhp); return P.hp - o; }
N heal_mp(N n) { const Derived *d = derived(); N o = P.mp; P.mp = MIN(P.mp + n, d->maxmp); return P.mp - o; }

int level_choices(u8 *v) { u8 c[16]; int n = 0, k = 0, i, j; if ((P.lv + 1) % 5 == 0) { for (i = 0; i < N_PERKS; i++) if (!has(i)) c[n++] = (u8)(100 + i); } else for (i = 0; i < 6; i++) c[n++] = (u8)i; while (k < 3 && n) { j = (int)below(n); v[k++] = c[j]; for (n--; j < n; j++) c[j] = c[j + 1]; } return k; }
void level_up(int c) { const Derived *d; P.lv++; P.base_hp += 4 + P.lv / 6; P.base_mp++; P.pending_lv = MAX(P.pending_lv - 1, 0); switch (c) { case 0: P.st += 2; break; case 1: P.te += 2; break; case 2: P.sp += 2; break; case 3: P.wi += 2; break; case 4: P.base_hp += 10; break; case 5: P.base_mp += 5; break; default: P.perks[P.np++] = (u8)(c - 100); } d = derived(); P.hp = d->maxhp; P.mp = d->maxmp; }
void absorb(void) { N l; P.exp += P.drops; P.drops = 0; l = P.lv + P.pending_lv; while (l < MAX_LV && P.exp >= exp_need(l)) P.exp -= exp_need(l), P.pending_lv++, l++; if (l >= MAX_LV) P.exp = 0; }
static int full(const u8 *p, int n) { while (n--) if (!*p++) return 0; return 1; }
int check_titles(int *v) {
    u8 c[N_TITLES]; N k = total_kills(); int s = seen_species(), i, n = 0, o7 = 0; for (i = 0; i < 3; i++) if (P.worn[i] && P.equip[i].tier == 7) o7 = 1; for (i = 0; i < P.nbag; i++) if (P.bag[i].tier == 7) o7 = 1;
    c[0] = 1; c[1] = k >= 100; c[2] = k >= 1000; c[3] = s >= 10; c[4] = s >= N_SPECIES; c[5] = P.quest_done >= 10; c[6] = P.quest_done >= 60; for (i = 0; i < 5; i++) c[7 + i] = mastery_lv(P.mastery[i]) >= 10; c[12] = (u8)full(P.ore_seen + 1, 7); c[13] = (u8)o7; c[14] = (u8)full(P.core_seen, N_CORES); c[15] = P.shiny > 0; c[16] = P.blasts > 0;
    c[17] = P.boss[6] > 0; c[18] = P.abyss >= 10; c[19] = P.abyss >= 50; c[20] = P.boss[7] > 0; for (c[21] = 1, i = 0; i < 5; i++) if (P.town[i] < 5) c[21] = 0; c[22] = P.gold >= 100000L; c[23] = P.rescued >= 5; c[24] = P.sleeps >= 50; c[25] = P.faints >= 8;
    for (i = 0; i < N_TITLES; i++) if (c[i] && !P.titles[i]) P.titles[i] = 1, v[n++] = i; return n; }
