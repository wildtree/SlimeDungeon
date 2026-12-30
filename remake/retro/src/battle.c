/* 戦闘。battle.rs と一対一。notes を画面の側が一つずつ見せる */
#include "game.h"
Battle B;
#define EN(i) (&B.en[i])
static char pool[2600]; static int pn;
void clear_notes(void) { B.nn = 0; pn = 0; }
static void say(const char *s, int fx, int i, N d, int crit) { Note *n; int k = slen(s) + 1; if (B.nn >= LEN(B.notes) || pn + k > (int)sizeof pool) return; n = &B.notes[B.nn++]; n->text = pool + pn; mcpy(n->text, s, k); pn += k; n->fx = (u8)fx; n->i = i; n->d = d; n->crit = (u8)crit; }
#define SAY(s) say(s, F_NONE, 0, 0, 0)
#define SAYS(s, e) say(s, F_SFX, e, 0, 0)
#define SAYD(s, f, d) say(s, f, 0, d, 0)
int is_alive(int i) { return i >= 0 && i < B.ne && EN(i)->hp > 0 && !EN(i)->gone; }
int alive(int *v) { int i, n = 0; for (i = 0; i < B.ne; i++) if (is_alive(i)) { if (v) v[n] = i; n++; } return n; }
static int bossy(int i) { return EN(i)->sp >= BOSS0 || EN(i)->big; }
int it_icon(int it) { switch (it) { case I_ATK: case I_STEAL: return S_i_atk; case I_BIG: case I_BOOM: return S_i_big; case I_CHARGE: case I_FUSE: return S_i_chg; case I_GUARD: case I_MIRROR: return S_i_def; case I_MAGIC: case I_DRAIN: return S_i_mag; case I_HEAL: case I_SUMMON: return S_i_heal; case I_FLEE: return S_i_flee; case I_IDLE: return S_i_zzz; } return S_i_stat; }
const char *it_text(int it, int a) {
    static const char *const T[17] = {"攻撃", "ためる", "大技", "防御", "魔法", "回復", "毒", "眠り", "しびれ", "逃げる", "ぼんやり", "盗む", "", "爆発！", "呼ぶ", "鏡", "吸収"}, *const M[5] = {"魔法", "火魔法", "水魔法", "雷魔法", "土魔法"};
    return it == I_MAGIC ? M[a <= 4 ? a : 0] : it == I_FUSE ? (a == 3 ? "爆発3" : a == 2 ? "爆発2" : "爆発1") : T[it]; }
static N ratio(N a, N d) { return a <= 0 ? 0 : a * a / (a + MAX(d, 0)); }
static N base_atk(N l) { return 5 + l * 135 / 100 + l * l * 8 / 1000; }
static N fx3(N b, N a, N c) { b = b * a / 100 * c / 100; return MAX(b, 1); }
static void spawn(Enemy *e, int sp, int var, N lv, int tier) {
    const Species *s = &SPECIES[sp]; const Var *v = &VARIANT[var]; mset(e, 0, sizeof *e); e->sp = sp; e->var = var; e->tier = tier; e->lv = lv; e->hp = e->maxhp = fx3(10 + lv * 5 + lv * lv * 11 / 100, s->hp, v->b); e->atk = fx3(base_atk(lv), s->atk, v->c); e->def = fx3(2 + lv * 11 / 10, s->def, v->d); e->spd = fx3(4 + lv * 3 / 10, s->spd, v->e); e->mag = fx3(base_atk(lv) * 9 / 10, s->mag, 100); e->it = I_ATK; e->weak = s->weak;
    scpy(e->label, sp == METAL ? fm("%s%sスライム", v->a, TIER[tier]) : fm("%s%s", v->a, s->name), sizeof e->label); }
/* おわりの字。二バイトの字なら 0 */
static int tail(const char *s) { int c = 0; while (*s) if (LEAD(*s)) c = 0, s += 2; else c = *s++; return c; }
static void relabel(void) {
    int i, j, c; for (i = 0; i < B.ne; i++) { char *l = EN(i)->label; int n = slen(l), same = 0; u8 used[8], any = 0; c = tail(l); if (c >= 'A' && c <= 'H') continue; mset(used, 0, 8);
        for (j = 0; j < B.ne; j++) { const char *m = EN(j)->label; if (!scmp(m, l)) same++; else if (slen(m) == n + 1 && sbegin(m, l)) { any = 1; if (m[n] >= 'A' && m[n] <= 'H') used[m[n] - 'A'] = 1; } }
        if (any || same > 1) { for (c = 0; c < 7 && used[c]; c++) ; if (n + 2 <= (int)sizeof EN(i)->label) l[n] = (char)('A' + c), l[n + 1] = 0; } } }

/* ---- 敵の行動予告 */
static void plan(int i) {
    Enemy *e = EN(i); int k, n = alive(0), hurt = 0, it = I_ATK, a = 0; N t = e->t++, x; for (k = 0; k < B.ne; k++) if (is_alive(k) && EN(k)->hp * 10 < EN(k)->maxhp * 7) hurt = 1; x = below(100);
    if (e->it == I_CHARGE) { e->it = I_BIG; return; } if (e->big && e->sp < BOSS0 && t % 4 == 2) { e->it = I_CHARGE; return; }
#define MG(v) (it = I_MAGIC, a = (v))
    switch (e->sp) {
    case GREEN: case PUDDING: if (x < (e->sp == GREEN ? 15 : 20)) it = I_IDLE; break; case BLUE: if (x < 35) MG(WATER); break; case RED: if (x < 35) MG(FIRE); break; case YELLOW: if (x < 25) MG(BOLT); else if (x < 42) it = I_SHOCK; break; case SOIL: if (x < 25) it = I_GUARD; else if (x < 45) it = I_CHARGE; break;
    case POISON: if (x < 40) it = I_POISON; break; case RUBBER: if (x < 20) it = I_CHARGE; break; case SPIKE: if (x < 25) it = I_GUARD; break; case SLEEPY: if (x < 32) it = I_SLEEP; else if (x < 58) it = I_IDLE; break; case MIST: if (x < 45) MG(WATER); break; case ICE: if (x < 45) MG(WATER); else if (x < 65) it = I_GUARD; break;
    case HEALER: if (hurt) it = I_HEAL; else if (x < 40) it = I_IDLE; break; case GOLD: it = e->stolen > 0 || t > 2 ? I_FLEE : I_STEAL; break; case BOMB: e->fuse = e->fuse ? e->fuse - 1 : 3; if (e->fuse) it = I_FUSE, a = e->fuse; else it = I_BOOM; break;
    case MIMIC: if (x < 40) it = I_CHARGE; break; case MAGE: if (x < 15) it = I_SLEEP; else if (x < 85) MG(1 + (int)(x % 4)); else it = I_IDLE; break; case KNIGHT: if (x < 45) it = I_GUARD; break; case MIRROR: if (x < 40) it = I_IDLE; break; case SHADOW: if (x < 30) it = I_DRAIN; else if (x < 50) it = I_CHARGE; break;
    case JEWEL: if (x < 45) it = I_FLEE; break; case METAL: if (x < 28 && t > 0) it = I_FLEE; else if (x < 45) it = I_IDLE; break;
    case 22: k = (int)(t % 4); if (k == 3) it = I_CHARGE; else if (k == 1 && e->hp * 2 < e->maxhp && n < 3 && x < 60) it = I_SUMMON; break;
    case 23: k = (int)(t % 5); if (k == 1) MG(WATER); else if (k == 2) it = I_GUARD; else if (k == 3) it = I_CHARGE; break; case 24: k = (int)(t % 5); if (k == 0 || k == 2) MG(FIRE); else if (k == 4) it = I_CHARGE; break; case 25: k = (int)(t % 6); if (k == 1) MG(BOLT); else if (k == 3) it = I_SHOCK; else if (k == 5) it = I_CHARGE; break;
    case 26: k = (int)(t % 5); if (k == 0) it = I_POISON; else if (k == 2 && n < 4) it = I_SUMMON; else if (k == 3) { if (hurt) it = I_HEAL; else MG(EARTH); } else if (k == 4) it = I_CHARGE; break;
    case 27: k = (int)(t % 5); if (k == 0) it = I_MIRROR; else if (k == 1 || k == 3) MG(WATER); else if (k == 4) it = I_CHARGE; break; case 28: k = (int)(t % 6); if (k == 0 && n < 3) it = I_SUMMON; else if (k == 2) MG(1 + (int)(x % 4)); else if (k == 3) it = I_GUARD; else if (k == 5) it = I_CHARGE; break;
    default: e->weak = (u8)(1 + t % 4); k = (int)(t % 7); if (k == 1 || k == 4) MG(1 + (int)((t + 1) % 4)); else if (k == 2) it = I_DRAIN; else if (k == 3) it = x < 50 ? I_MIRROR : I_SHOCK; else if (k == 6) it = I_CHARGE; }
    e->it = (u8)it; e->ia = (u8)a; }

void battle_new(int fi, int adv) {
    const Foe *f = &D.foes[fi]; N lv = dive_lv(); int i, tier = (int)dive_tier(); const Duel *u = 0; mset(&B, 0, sizeof B); clear_notes(); spawn(EN(0), f->sp, f->var, lv, tier); B.ne = 1; for (i = 0; i < f->nm; i++) spawn(EN(B.ne++), f->mates[i], 0, lv, tier);
    if (f->duel >= 0 && P.run && f->duel < P.run->s.ns) u = P.run->s.steps[f->duel].duel;
    if (u) { Enemy *e = EN(0); lv = u->lv; spawn(e, u->sp, 0, lv, tier); e->big = 1; e->hp = MAX(e->hp * u->hp / 100, 1); e->maxhp = e->hp; e->atk = e->atk * u->atk / 100; e->mag = e->mag * u->atk / 100; e->def = e->def * u->def / 100; scpy(e->label, u->name, sizeof e->label - 1); B.ne = 1; for (i = 0; i < u->nm; i++) spawn(EN(B.ne++), u->mates[i], 0, MAX(lv * 8 / 10, 1), tier); }
    B.boss = f->boss; B.lv = lv; B.omen = D.omen; B.floor = D.floor; B.blessed = D.blessed; B.d = D.d; B.duel = f->duel; B.first = adv; B.used_guts = D.guts; B.act.k = A_GUARD; relabel(); for (i = 0; i < B.ne; i++) plan(i);
    SAYS(fm(B.boss ? "%sが 立ちはだかる！" : B.ne > 1 ? "%sたちが あらわれた！" : "%sが あらわれた！", EN(0)->label), E_encounter); if (adv > 0) SAY("相手は こちらに気づいていない！ 先制攻撃のチャンス。");
    if (adv < 0) { SAY("不意をつかれた！"); for (i = 0; i < B.ne; i++) B.queue[B.nqu++] = i; B.act.k = A_SLEEP; } if (u && u->word[0]) SAY(fm("「%s」", u->word)); }
void battle_begin(Act a) {
    N me, key[10]; int w = weapon(), arm = P.worn[0], i, j, n = 0, sp = a.k == A_ATTACK || a.k == A_TECH; B.act = a; B.turn++; B.guard = a.k == A_GUARD; B.parry = 0; me = derived()->spd; me += below(6); if (w == DAGGER && arm) me += 500; if (w == HAMMER && arm && sp) me -= 500;
    if (B.guard || (w == SWORD && a.k == A_TECH && a.a == 1)) me += 2000; if (B.first > 0 || (B.turn == 1 && has(9) && B.first >= 0)) me += 1000;
#define ADD(s, who) { for (j = n; j > 0 && key[j - 1] < (s); j--) key[j] = key[j - 1], B.queue[j] = B.queue[j - 1]; key[j] = (s); B.queue[j] = (who); n++; }
    ADD(me, -1); for (i = 0; i < B.ne; i++) if (is_alive(i)) { N s = EN(i)->spd + below(6); if (B.first > 0) continue; ADD(s, i); if (EN(i)->sp == 25 && !(B.turn & 1)) { s /= 2; ADD(s, i); } }
    B.nqu = n; B.first = 0; }

/* ---- 共通 */
static void kill(int t) {
    Enemy *e = EN(t); int k; if (e->gone) return; e->hp = 0; say(fm("%sを やっつけた！", e->label), F_DIE, t, 0, 0); if (B.nt < LEN(B.tally)) { B.tally[B.nt].sp = e->sp; B.tally[B.nt].var = e->var; B.tally[B.nt].tier = e->tier; B.tally[B.nt++].lv = e->lv; }
    P.kills[e->sp]++; if (e->var == 5) P.shiny++; if (B.duel < 0 || e->sp < BOSS0) qu_kill(e->sp, e->var > 0); on_kill(e->sp, e->var > 0, B.d, B.duel >= 0 && e->big); e->gone = 1; if (e->stolen > 0) { P.gold += e->stolen; SAY(fm("盗まれた%ldGを とりもどした。", e->stolen)); } k = (int)mods()->mp_kill; if (k > 0) heal_mp(k); }
static void damage(int t, N dm, int crit) { Enemy *e = EN(t); e->hp = MAX(e->hp - dm, 0); e->sleep = 0; say(crit ? fm("会心の一撃！ %sに%ldのダメージ。", e->label, dm) : fm("%sに%ldのダメージ。", e->label, dm), F_HIT, t, dm, crit); }
#define DEAD(t) if (EN(t)->hp == 0) kill(t)
static int target(int t) { int v[4]; return is_alive(t) ? t : alive(v) ? v[0] : -1; }
static void poison_en(int t) { if (!EN(t)->poison) SAY(fm("%sは 毒におかされた。", EN(t)->label)); EN(t)->poison = 5; }
static void sleep_en(int t) { EN(t)->sleep = (int)range(2, 3); SAY(fm("%sは 眠ってしまった。", EN(t)->label)); }
static void stun_en(int t) { Enemy *e = EN(t); e->stun = 1; if (e->it == I_BIG) e->it = I_ATK; SAY(fm("%sは ひるんだ！", e->label)); }
static void join_en(const Enemy *e) { int i; for (i = 0; i < B.ne; i++) if (!is_alive(i)) break; if (i < B.ne) B.en[i] = *e; else if (B.ne < 4) B.en[B.ne++] = *e; relabel(); }
static N power_mul(int t) { N m = 100 + 3 * stars(EN(t)->sp); if (has(14) && P.hp * 10 <= derived()->maxhp * 3) m += 50; if (B.blessed) m += 25; return m; }

/* ---- 冒険者 */
static void train(int n) { int w = weapon(), i; N a, b; if (!P.worn[0]) return; a = mastery_lv(P.mastery[w]); P.mastery[w] += n; b = mastery_lv(P.mastery[w]); if (b > a) { SAYS(fm("%sの熟練度が%ldに上がった！", KIND[w], b), E_level); for (i = 0; i < 3; i++) if (TECH_LV[i] == b) SAY(fm("技「%s」をひらめいた！", TECH[w][i].name)); } }
static void hit(int t, N pow, int pierce, int stun) {
    static const u8 TY[5] = {SLASH, BLUNT, PIERCE, SLASH, ARCANE}; Derived d = *derived(); const Mods *m = &d.m; int arm = P.worn[0], w = weapon(), i, sp, ty, asleep, crit; Enemy *e; N def, dm, ph, n;
    if (EN(t)->sp != KNIGHT) for (i = 0; i < B.ne; i++) if (is_alive(i) && EN(i)->sp == KNIGHT && EN(i)->guard && i != t) { SAY(fm("%sが 仲間をかばった！", EN(i)->label)); t = i; break; }
    ty = TY[arm ? w : HAMMER]; e = EN(t); sp = e->sp; asleep = e->sleep > 0;
    if (!asleep && pct(sp == MIST && !m->mist ? 40 : 4 - MIN(d.spd, 20) / 5)) { say(fm("%sは ひらりとかわした。", e->label), F_MISS, t, 0, 0); return; }
    crit = asleep || pct(d.crit); def = e->def * (e->guard ? 2 : 1); if (pierce) def = sp == METAL ? def / 12 : 0; else if (crit) def = sp == METAL ? def / 10 : def / 2;
    dm = ratio(d.atk, def) * pow / 100 * (crit ? 170 : 100) / 100; ph = SPECIES[sp].phys[ty]; dm = dm * (sp == MIST && m->mist ? MAX(ph, 110) : ph) / 100; if (m->elem) { if (e->weak == m->elem) dm = dm * (140 + m->elem_pw + m->weak) / 100; else if (SPECIES[sp].resist == m->elem) dm = dm * 70 / 100; }
    dm = dm * power_mul(t) / 100; dm = dm * range(90, 110) / 100; dm = MAX(dm, 1); P.best_dmg = MAX(P.best_dmg, dm); damage(t, dm, crit); if (m->leech > 0) heal(MAX(dm * m->leech / 100, 1));
    if (m->splash > 0) { int v[4], c = alive(v); n = dm * m->splash / 100; for (i = 0; i < c; i++) if (v[i] != t && n > 0) { damage(v[i], n, 0); DEAD(v[i]); } }
    if (m->steal > 0 && pct(m->steal)) P.goo++, B.stolen_mat++, SAY("スライムゼリーをすくい取った。");
    if ((sp == SPIKE && arm && w != SPEAR) || (sp == RUBBER && ty == BLUNT)) { n = nclamp(dm / (sp == SPIKE ? 4 : 3), 1, derived()->maxhp / 6); P.hp -= n; SAYD(fm(sp == SPIKE ? "とげが刺さって%ldのダメージ！" : "はね返されて%ldのダメージ！", n), F_PHIT, n); }
    if (e->hp > 0) { int bs = bossy(t), cut = bs ? 4 : 1;
        if (!bs && pct(m->death)) e->hp = 0, SAY("影が命を刈りとった！");
        else { if ((stun && (!bs || pct(35))) || pct(m->stun / cut)) stun_en(t); if (pct(m->freeze / cut)) SAY(fm("%sは 凍りついた！", e->label)), e->stun = 1; if (pct(m->poison)) poison_en(t); if (pct(m->sleep / cut)) sleep_en(t);
            if (sp == PUDDING && ty == SLASH && e->hp >= 8 && alive(0) < 4) { Enemy c = *e; c.hp /= 2; e->hp -= c.hp; c.var = 0; c.big = 0; scpy(c.label, SPECIES[PUDDING].name, sizeof c.label); c.sleep = 0; join_en(&c); say("プリンスライムは ふたつに分かれた！", F_JOIN, 0, 0, 0); } } }
    DEAD(t); }
static void magic_hit(int t, N dm, int el) {
    Enemy *e = EN(t); const Derived *d = derived(); N wk = d->m.weak; if ((e->sp == MIRROR && !e->sleep) || e->mirror) { N n = nclamp(dm / 3, 1, d->maxhp / 4); P.hp -= n; SAYD(fm("鏡が魔法をはね返した！ %ldのダメージ。", n), F_PHIT, n); return; }
    dm = dm * SPECIES[e->sp].phys[ARCANE] / 100; if (el) { if (e->weak == el) dm = dm * (150 + wk) / 100; else if (SPECIES[e->sp].resist == el) dm = dm * 50 / 100; } dm = dm * power_mul(t) / 100; dm = dm * range(92, 108) / 100; damage(t, MAX(dm, 1), 0); DEAD(t); }
static void tech(int k, int t) {
    int w = weapon(), h, i, n, v[4], q[4], c, st; const Tech *a = &TECH[w][k]; N x; if (P.mp < a->mp) { SAY("MPが足りない！"); return; } P.mp -= a->mp; train(2); SAYS(fm("%sの「%s」！", P.name, a->name), E_tech);
    if (w == SWORD && k == 1) { B.parry = 1; return; } if (w == STAFF && k == 0) { x = heal_mp(8 + derived()->maxmp / 6); SAYD(fm("MPが%ld回復した。", x), F_PHEAL, 0); return; }
    if (a->all) n = alive(v); else { v[0] = target(t); n = v[0] >= 0; }
    for (h = 0; h < a->hits; h++) for (i = 0; i < n; i++) { int o = v[i]; if (a->hits > 2) { c = alive(q); if (!c) break; o = q[(int)below(c)]; } else if (!is_alive(o)) continue; st = (int)below(100);
        if (w == STAFF) { x = ratio(derived()->mag, EN(o)->def / 2) * a->pow / 100; magic_hit(o, x, NONE); } else { hit(o, a->pow * (w == HAMMER ? 110 : 100) / 100, a->pierce, a->stun > 0 && st < a->stun); if (is_alive(o) && pct(a->poison)) poison_en(o); } } }
static void spell(int k, int l, int t) {
    const Spell *s = &SPELL[k]; N c = spell_cost(k, l), up = 100 + 14 * (l - 1), fc = 100, mag, n; int v[4], nv, i; if (P.mp < c) { SAY("MPが足りない！"); return; } P.mp -= c; say(fm("%sは %sをとなえた！", P.name, s->name), F_CAST, s->elem, 0, 0); mag = derived()->mag; if (s->pow > 0) fc = 100 + B.focus, B.focus = 0; nv = alive(v);
    switch (k) {
    case GREEN: n = heal((12 + mag * 11 / 10) * up / 100); SAYD(fm("HPが%ld回復した。", n), F_PHEAL, n); break; case HEALER: n = heal((30 + mag * 26 / 10) * up / 100); B.poison = B.shock = 0; SAYD(fm("HPが%ld回復した。", n), F_PHEAL, n); break;
    case PUDDING: B.clone = 1; SAY("分身があらわれた。"); break; case RUBBER: B.rubber = 4 + l / 2; SAY("体がゴムのようにはずむ。"); break; case MIST: B.mist = 4 + l / 2; SAY("霧が体をつつむ。"); break; case KNIGHT: B.protect = 6 + l; SAY("守りがかたくなった。"); break; case MIRROR: B.reflect = 5 + l / 2; SAY("光の鏡があらわれた。"); break; case MAGE: B.focus = 110 + 15 * l; SAY("魔力が高まっていく……。"); break;
    case SLEEPY: for (i = 0; i < nv; i++) if (pct(bossy(v[i]) ? 12 : 55 + l * 7)) sleep_en(v[i]); else SAY(fm("%sには効かなかった。", EN(v[i])->label)); break;
    case GOLD: n = MIN((20 + P.lv * 6 * l), P.gold); P.gold -= n; SAY(fm("%ldGを投げつけた！", n)); for (i = 0; i < nv; i++) { N dm = ratio(n * 3 / 4 + mag / 2, EN(v[i])->def / 2) * (EN(v[i])->sp == METAL ? 40 : 100) / 100; damage(v[i], MAX(dm, 1), 0); DEAD(v[i]); } break;
    default: if (!s->all) v[0] = target(t), nv = v[0] >= 0;
        for (i = 0; i < nv; i++) { Enemy *e = EN(v[i]); N dm, h0 = e->hp; if (!is_alive(v[i])) continue; dm = ratio(mag, e->def / (k == SPIKE ? 4 : 2)) * s->pow / 100 * up / 100 * fc / 100; magic_hit(v[i], dm, s->elem); if (k == SHADOW) { n = heal((h0 - e->hp) / 2); if (n > 0) SAYD(fm("HPを%ld吸いとった。", n), F_PHEAL, n); }
            if (is_alive(v[i])) { if (k == POISON) poison_en(v[i]); if (k == ICE && pct(bossy(v[i]) ? 8 : 25 + l * 3)) e->stun = 1, SAY(fm("%sは 凍りついた！", e->label)); } } } }
void use_item(int i, N *h, N *m) { *h = *m = 0; switch (i) { case POTION: *h = heal(MAX(derived()->maxhp / 4, 40)); break; case HIPOTION: *h = heal(MAX(derived()->maxhp / 2, 120)); break; case ELIXIR: *h = heal(9999); *m = heal_mp(999); break; case ETHER: *m = heal_mp(MAX(derived()->maxmp / 4, 15)); break; case HIETHER: *m = heal_mp(MAX(derived()->maxmp * 6 / 10, 50)); } }
static void item(int i, int t) {
    int v[4], n, k; N h, m; if (P.items[i] <= 0) return; P.items[i]--; SAYS(fm("%sを使った。", ITEM[i].name), E_pick); n = alive(v);
    switch (i) {
    case FIREBOTTLE: for (k = 0; k < n; k++) magic_hit(v[k], 14 + B.lv * 5, FIRE); break; case SMOKE: if (B.boss) SAY("ぬしには効かなかった。"); else B.out = FLED, B.nqu = 0, SAYS("煙にまぎれて逃げた！", E_flee); break; case SLEEPDUST: for (k = 0; k < n; k++) if (pct(bossy(v[k]) ? 20 : 85)) sleep_en(v[k]); break;
    case SNACK: { Enemy *e; if ((t = target(t)) < 0) break; e = EN(t); if (bossy(t)) { h = e->maxhp / 20; e->hp = MIN(e->hp + h, e->maxhp); say(fm("%sは おいしそうに食べた。", e->label), F_EHEAL, t, h, 0); break; }
        e->gone = 1; say(fm("%sは よろこんで帰っていった。", e->label), F_GONE, t, 0, 0); if (e->sp < N_CORES) add_core(e->sp, 1), SAYS(fm("おれいに%sの核をくれた！", CORE_NAME[e->sp]), E_quest); else if (e->sp == METAL) P.ore[e->tier] += 2, P.ore_seen[e->tier] = 1, SAYS(fm("おれいに%sの鉱石をくれた！", TIER[e->tier]), E_quest); else if (e->sp == JEWEL) P.gem++, SAYS("おれいに宝石をくれた！", E_quest); break; }
    default: use_item(i, &h, &m); if (i == ANTIDOTE || i == ELIXIR) B.poison = B.shock = 0; SAYD(h > 0 ? fm("HPが%ld回復した。", h) : m > 0 ? fm("MPが%ld回復した。", m) : "体が軽くなった。", F_PHEAL, h); } }
static void my_turn(void) {
    int w = weapon(), arm = P.worn[0], n, i, t, st; N c, es = 0; const Mods *m;
    if (B.asleep > 0) { B.asleep--; SAY(B.asleep > 0 ? "ぐっすり眠っている……。" : "眠っていたが 目がさめた。"); return; } if (B.shock) { B.shock = 0; SAY("体がしびれて動けない！"); return; }
    switch (B.act.k) {
    case A_GUARD: heal_mp(has(4) ? 3 : 1); SAYS("身を守っている。", E_guard); break;
    case A_FLEE: if (B.boss) { SAY("ぬしからは 逃げられない！"); break; } for (i = 0; i < B.ne; i++) if (is_alive(i)) es = MAX(es, EN(i)->spd); c = nclamp(55 + (derived()->spd - es) * 4 + B.turn * 10, 25, 100); if (pct(c)) B.out = FLED, B.nqu = 0, SAYS("うまく逃げきった！", E_flee); else SAY("回りこまれてしまった！"); break;
    case A_ATTACK: t = target(B.act.t); if (t < 0) break; train(1); n = arm && w == DAGGER ? 2 : 1; SAYS(fm("%sの攻撃！", P.name), E_swing);
        while (n--) { st = arm && w == HAMMER && pct(22); i = target(t); if (i >= 0) hit(i, arm ? WPOW[w] : 80, 0, st); }
        if (arm && w == SPEAR) for (i = 0; i < B.ne; i++) if (i > t && is_alive(i)) { hit(i, 50, 0, 0); break; }
        m = mods(); c = m->mp_hit; if (pct(m->twice) && (i = target(t)) >= 0) SAY("つづけて もう一撃！"), hit(i, arm ? WPOW[w] : 80, 0, 0); if (arm && w == STAFF) heal_mp(2 + P.lv / 12); heal_mp(c); break;
    case A_TECH: tech(B.act.a, B.act.t); break; case A_SPELL: spell(B.act.a, B.act.b, B.act.t); break; case A_ITEM: item(B.act.a, B.act.t); } }

/* ---- 敵 */
static int dodge(void) { if (B.clone) { B.clone = 0; SAYD("分身が身代わりになった！", F_PMISS, 0); return 1; } if (pct(MIN(derived()->eva + (B.mist > 0 ? 35 : 0), 75))) { SAYD("ひらりとかわした！", F_PMISS, 0); return 1; } return 0; }
static int hurt(int i, N pow) {
    N def, dm, th; const Derived *d; if (dodge()) return 0; d = derived(); th = d->m.thorns; def = d->def * (B.protect > 0 ? 150 : 100) / 100; dm = ratio(EN(i)->atk, def) * pow / 100; dm = dm * range(88, 112) / 100; if (B.guard) dm = dm * (has(4) ? 20 : 40) / 100; if (B.parry) dm = dm * 35 / 100; if (B.rubber > 0) dm /= 2;
    dm = MAX(dm * (100 - MIN(d->m.phys_res, 60)) / 100, 1); P.hp -= dm; B.asleep = 0; SAYD(fm("%ldのダメージを受けた。", dm), F_PHIT, dm); if (th > 0 && P.hp > 0) { damage(i, MAX(dm * th / 100, 1), 0); DEAD(i); } if (B.parry && P.hp > 0 && is_alive(i)) SAY("すかさず反撃！"), hit(i, 120, 0, 0); return 1; }
static void hurt_magic(int i, N pow, int el) {
    Enemy *e = EN(i); N dm, md; const Derived *d = derived(); if (B.reflect > 0 || pct(d->m.reflect)) { dm = ratio(e->mag, e->def / 2) * pow / 100; SAYD("魔法をはね返した！", F_PMISS, 0); damage(i, MAX(dm, 1), 0); DEAD(i); return; }
    if (dodge()) return; d = derived(); md = d->def * 6 / 10 + P.wi / 2; dm = ratio(e->mag, md) * pow / 100; dm = dm * range(90, 110) / 100; if (B.guard) dm = dm * (has(4) ? 25 : 50) / 100; dm = dm * (100 - MIN(d->m.res[el], 90)) / 100 * (100 - MIN(d->m.mag_res, 60)) / 100; dm = MAX(dm, 1); P.hp -= dm; B.asleep = 0; SAYD(fm("%ldのダメージを受けた。", dm), F_PHIT, dm); }
static void en_turn(int i) {
    Enemy *e = EN(i); const char *l = e->label; N n, h, q; int k, v[4], c; const Derived *d;
    if (e->sleep > 0) { e->sleep--; SAY(fm("%sは 眠っている。", l)); return; } if (e->stun) { e->stun = 0; SAY(fm("%sは 動けない。", l)); return; }
    switch (e->it) {
    case I_ATK: SAY(fm("%sの攻撃！", l)); hurt(i, 100); break; case I_CHARGE: SAYS(fm("%sは 力をためている……！", l), E_charge); break; case I_BIG: SAYS(fm("%sの 渾身の一撃！！", l), E_big); hurt(i, 230); break;
    case I_GUARD: e->guard = 1; SAYS(fm("%sは 身を固めている。", l), E_guard); break; case I_MIRROR: e->mirror = 1; SAYS(fm("%sは 魔法の鏡をはった！", l), E_magic); break; case I_MAGIC: say(fm("%sは %sの魔法をとなえた！", l, ELEM[e->ia]), F_CAST, e->ia, 0, 0); hurt_magic(i, 100, e->ia); break;
    case I_DRAIN: say(fm("%sは 体力を吸いとろうとしている！", l), F_CAST, 0, 0, 0); h = P.hp; hurt_magic(i, 90, 0); n = MAX(h - P.hp, 0); if (n > 0) e->hp = MIN(e->hp + n, e->maxhp); break;
    case I_HEAL: { N best = 0; int t = -1; for (k = 0; k < B.ne; k++) if (is_alive(k)) { h = EN(k)->hp * 100 / EN(k)->maxhp; if (t < 0 || h < best) best = h, t = k; } if (t >= 0) { Enemy *o = EN(t); n = MAX(MIN(e->mag * 2, o->maxhp / 3), 4); o->hp = MIN(o->hp + n, o->maxhp); say(fm("%sの いやしの光！ %sが%ld回復。", l, o->label, n), F_EHEAL, t, n, 0); } break; }
    case I_POISON: say(fm("%sは 毒の泡をとばした！", l), F_CAST, 0, 0, 0); if (!dodge()) { if (pct(75 * (100 - MIN(mods()->res_poison, 100)) / 100)) B.poison = 1, SAYS("毒におかされた！", E_hurt); else SAY("毒を受けつけなかった。"); } if (bossy(i)) hurt_magic(i, 60, 0); break;
    case I_SLEEP: say(fm("%sは 眠りの歌をうたった♪", l), F_CAST, 0, 0, 0); if (pct(55 * (100 - MIN(mods()->res_ail, 100)) / 100)) B.asleep = 1 + below(2), SAY("眠ってしまった！"); else SAY("なんとか眠気をこらえた。"); break;
    case I_SHOCK: say(fm("%sは 電気をはなった！", l), F_CAST, BOLT, 0, 0); hurt_magic(i, 50, BOLT); if (pct(50 * (100 - MIN(mods()->res_ail, 100)) / 100)) B.shock = 1, SAY("体がしびれた！"); break;
    case I_FLEE: e->gone = 1; say(fm("%sは 逃げだした。", l), F_GONE, i, 0, 0); break; case I_IDLE: k = (int)below(3); SAY(fm(k == 0 ? "%sは ぷるぷるしている。" : k == 1 ? "%sは ようすを見ている。" : "%sは あくびをした。", l)); break;
    case I_STEAL: SAY(fm("%sは お金をねらっている！", l)); if (hurt(i, 60)) { n = nclamp(P.gold * 8 / 100, 0, 50 + B.lv * 30); if (n > 0) P.gold -= n, e->stolen += n, SAYS(fm("%ldGを盗まれた！", n), E_hurt); } break; case I_FUSE: SAYS(fm("%sの導火線が ちりちり燃えている……あと%d！", l, (int)e->ia), E_charge); break;
    case I_BOOM: SAYS(fm("%sは 大爆発した！！", l), E_boom); d = derived(); n = ratio(e->atk * 5, d->def) * (100 - MIN(d->m.boom_res, 100)) / 100 * (100 - MIN(d->m.res[1], 80)) / 100; if (B.guard) n /= has(4) ? 4 : 2; n = MAX(MIN(n, d->maxhp * 85 / 100), 1); P.hp -= n; B.boomed = 1; SAYD(fm("%ldのダメージ！", n), F_PHIT, n); e->gone = 1; e->hp = 0; c = alive(v); for (k = 0; k < c; k++) if (!bossy(v[k])) { q = EN(v[k])->maxhp / 2; damage(v[k], q, 0); DEAD(v[k]); } say("", F_GONE, i, 0, 0); break;
    case I_SUMMON: { static const u8 K1[3] = {POISON, SLEEPY, HEALER}, K2[3] = {KNIGHT, MAGE, HEALER}; int sp = e->sp, kd = sp == 22 ? (below(1), GREEN) : (sp == 26 ? K1 : K2)[(int)below(3)]; Enemy x; char nm[44]; spawn(&x, kd, 0, MAX(e->lv * 8 / 10, 1), 1); mcpy(nm, x.label, 44); join_en(&x); for (k = B.ne - 1; k > 0; k--) if (is_alive(k) && sbegin(EN(k)->label, nm)) break; plan(k); say(fm("%sは %sを呼んだ！", l, nm), F_JOIN, 0, 0, 0); } } }

static void check(void) {
    if (B.out != GOING) return; if (P.hp <= 0) { if (has(6) && !B.used_guts) B.used_guts = 1, P.hp = 1, SAYS("不屈の心で 踏みとどまった！", E_quest); else { P.hp = 0; B.out = LOSE; B.nqu = 0; SAYS(fm("%sは 目の前が まっくらになった……。", P.name), E_ko); return; } } if (!alive(0)) B.out = WIN, B.nqu = 0; }
static void end_round(void) {
    int v[4], n = alive(v), i; N dm, mx = derived()->maxhp, rg = derived()->m.regen;
    for (i = 0; i < n; i++) { Enemy *e = EN(v[i]); e->guard = 0; if (e->poison > 0) { e->poison--; dm = MAX(e->maxhp * 8 / 100, 1); if (bossy(v[i])) dm = MAX(dm / 4, 1); e->hp = MAX(e->hp - dm, 0); say(fm("%sは 毒で%ldのダメージ。", e->label, dm), F_HIT, v[i], dm, 0); DEAD(v[i]); } }
    if (B.poison) dm = MAX(mx * 5 / 100, 1), P.hp -= dm, SAYD(fm("毒で%ldのダメージ。", dm), F_PHIT, dm); if (rg > 0 && P.hp > 0 && P.hp < mx) dm = heal(MAX(mx * rg / 100, 1)), SAYD(fm("体力が%ld回復した。", dm), F_PHEAL, dm);
    if (B.rubber) B.rubber--; if (B.mist) B.mist--; if (B.protect) B.protect--; if (B.reflect) B.reflect--; B.guard = B.parry = 0; n = alive(v); for (i = 0; i < n; i++) { Enemy *e = EN(v[i]); if ((e->sp != 27 || e->t % 5) && !(e->t & 1)) e->mirror = 0; plan(v[i]); } }
void battle_step(void) { int w, i; if (B.out != GOING) return; if (B.nqu) { w = B.queue[0]; B.nqu--; for (i = 0; i < B.nqu; i++) B.queue[i] = B.queue[i + 1]; if (w < 0) my_turn(); else if (is_alive(w)) en_turn(w); } check(); if (B.out == GOING && !B.nqu) end_round(), check(); }

/* 勝利の報酬。v に文(しばらく有効)を並べる */
void spoils(int d, char **v, int *nv) {
    Mods m = *mods(); N ex = 0, g = 0, goo = B.stolen_mat, k, deep; char *got[24]; int i, n = 0, t, c = 0;
    for (i = 0; i < B.nt; i++) { int sp = B.tally[i].sp, var = B.tally[i].var, tier = B.tally[i].tier; N lv = B.tally[i].lv; const Species *s = &SPECIES[sp]; const Var *w = &VARIANT[var];
#define GOT(x) { char *q_ = x; if (c < LEN(got)) got[c++] = q_; }
        ex += (3 + lv * 3 / 2 + lv * lv * 6 / 100) * s->exp / 100 * w->f / 100; g += (3 + lv * 2) * s->gold / 100 * range(80, 120) / 100; if (pct(55 + m.drop / 2)) goo += 1 + (lv > 15) + (var == 1) * 3;
        k = (9 + w->g + (B.omen == 4) * 12) * (100 + m.core) / 100; if (sp < N_CORES && pct(k)) { int l = core_drop_lv(lv); add_core(sp, l); GOT(fm("%sの核Lv%d", CORE_NAME[sp], l)); }
        if (sp == METAL) { k = range(2, 3); P.ore[tier] += k; P.ore_seen[tier] = 1; GOT(fm("%sの鉱石×%ld", TIER[tier], k)); } else if ((sp == SOIL || sp == KNIGHT) && pct(8 + m.drop / 6)) { t = d == 7 ? 5 : d + 1; P.ore[t]++; P.ore_seen[t] = 1; GOT(fm("%sの鉱石", TIER[t])); }
        if (sp == JEWEL) { P.gem++; GOT("宝石"); } if (sp == MIMIC) { Gear x; t = d == 7 ? 6 : d + 1; gear_new(&x, (int)below(7), t); x.affix = (u8)range(1, 12); x.plus = 1; GOT(gear_name(&x)); if (P.nbag < 40) bag_add(&x); }
        if (pct(4 + m.drop / 10)) { static const u8 I[4] = {POTION, ANTIDOTE, ETHER, FIREBOTTLE}; t = I[(int)below(4)]; if (give_item(t)) GOT((char *)ITEM[t].name); } }
    deep = 100 + 6 * MIN(B.floor - 1, 20); ex = ex * deep / 100 * (100 + m.exp + (B.omen == 2 ? 20 : 0)) / 100; g = g * (100 + m.gold + (B.omen == 1 ? 100 : 0)) / 100; P.drops += ex; P.gold += g; P.goo += goo; if (B.boomed) P.blasts++;
    if (B.nt) v[n++] = goo > 0 ? fm("経験のしずく+%ld  %ldG  ゼリー×%ld", ex, g, goo) : fm("経験のしずく+%ld  %ldG", ex, g); for (i = 0; i < c; i++) v[n++] = fm("%sを手に入れた！", got[i]);
    if (m.after > 0 && P.hp > 0) heal(derived()->maxhp * m.after / 100); if (B.duel >= 0) on_reach(B.duel); else if (B.boss) for (i = 0; i < B.nt; i++) if (B.tally[i].sp >= BOSS0) { P.boss[B.tally[i].sp - BOSS0]++; break; } *nv = n; }
