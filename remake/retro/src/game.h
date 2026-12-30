/* ゲームの中身(画面を持たない部分)。Rust 版の core/src と一対一 */
#ifndef GAME_H
#define GAME_H
#include "gfx.h"
/* ---- player */
typedef struct { u8 kind, tier, plus, affix, n; u8 k[3], l[3]; } EVEN Gear;   /* n: 核穴の数  k,l: 核の種類とLv(lが0なら空き) */
#define BAG_MAX 60
#define Q_MAX 16
typedef struct { u8 kind; int a; N n, prog; int d; N limit, gold, gp; u8 r0, r1, taken, client; } Quest;
typedef struct Run Run; typedef struct Medal Medal;
typedef struct {
    char name[34]; u8 girl, hard; N lv, exp, drops, hp, mp, base_hp, base_mp, st, te, sp, wi, gold, day, gp; int rank; N mastery[5]; u8 perks[16]; int np; N pending_lv;
    u8 worn[3]; Gear equip[3], bag[BAG_MAX]; int nbag; N items[N_ITEMS], bag_size; u8 cores[N_CORES][5], core_seen[N_CORES]; N ore[8]; u8 ore_seen[8]; N goo, gem, herb[3], kills[N_SPECIES], shiny, boss[9], abyss; u8 cleared, town[5], omens[N_DUNGEONS], meal, meal_ready;
    Quest quests[Q_MAX]; int nq; N quest_done, rescued; u8 titles[N_TITLES], title; N sleeps, faints, dives, steps, blasts, play; u8 in_dive; u32 seed; N best_dmg;
    Run *run; Medal *medals[40]; int nmedal; int wear; char *news[24]; int nnews; char told[48][33]; int ntold;
} Player;
extern Player P;
typedef struct { N hp, hp_flat, mp, mp_flat, atk, def, mag, spd, crit, eva, drop, core, gold, exp, sell, leech, regen, thorns, stun, poison, sleep, freeze, twice, death, splash, steal, mp_hit, mp_kill, after, heal, weak; u8 mist, elem; N elem_pw, res[5], phys_res, mag_res, boom_res, reflect, res_poison, res_ail, sight, stealth; } Mods;
typedef struct { N maxhp, maxmp, atk, def, mag, spd, crit, eva; Mods m; } Derived;
void gear_new(Gear *g, int kind, int tier); char *gear_name(const Gear *g); int gear_slot(const Gear *g); N gear_power(const Gear *g); const char *gear_stat(const Gear *g); N gear_price(const Gear *g);
char *core_effect(int kind, int lv, int slot); N spell_cost(int kind, int lv);
N exp_need(N lv); N mastery_lv(N p); N mastery_need(N l); extern const N RESEARCH[5];
#define MAX_LV 50
void player_new(const char *name, int girl, int hard, u32 s); void player_clear(void); const char *title_name(void); Medal *worn_medal(void); int has(int perk); int weapon(void); N wlv(void); int stars(int s); N item_count(void); N total_kills(void); int seen_species(void);
int spells(u8 *k, u8 *l); int techs(int *v); void add_core(int k, int lv); int dungeon_open(int d); const Mods *mods(void); const Derived *derived(void); void stale(void); /* 強さを数えなおさせる */ void clamp_hp(void); N heal(N n); N heal_mp(N n);
int level_choices(u8 *v); void level_up(int c); void absorb(void); int check_titles(int *v); int bag_add(const Gear *g); void bag_del(int i);
/* ---- quest */
enum { Q_HUNT, Q_ANY, Q_GOO, Q_HERB, Q_ORE, Q_CORE, Q_FLOOR, Q_BOSS, Q_LOST, Q_CHEST, Q_VARIANT };
const char *q_title(const Quest *q), *q_client(const Quest *q), *q_flavor(const Quest *q); char *q_goal(const Quest *q), *q_reward(const Quest *q); N q_have(const Quest *q); int q_done(const Quest *q); int quest_cap(void); int quest_taken(void); int quest_any_done(void); int quest_nth(int k);
int new_day(void); void refill(void); char *quest_report(int i); int rank_req(int rank, N *gp, int *boss); int rank_ready(void); void quest_del(int i);
void qu_kill(int sp, int var); void qu_floor(int d, N f); void qu_chest(void); void qu_lost(int d);
/* ---- dungeon */
#define MN 16
enum { T_FLOORING, T_WALL, T_HAZARD, T_DOWN, T_UP };
enum { OB_CHEST, OB_MIMIC, OB_BIG, OB_OPENED, OB_HERB, OB_FOUNTAIN, OB_DRY, OB_STONE, OB_LOST, OB_TALE };
typedef struct { i8 x, y; u8 k, a, b; } EVEN Obj; typedef struct { i8 x, y, ox, oy; int sp, var; u8 awake, boss, nm; int mates[3]; int duel; } Foe;    /* duel: -1 なし */
enum { EV_MSG, EV_SFX, EV_BATTLE, EV_STAIRS, EV_KO, EV_WARPED }; typedef struct { u8 k; int a, b; char *s; } Ev;
typedef struct { int d; N floor; u8 omen, map[256], seen[256], vis[256]; Obj objs[60]; int no; Foe foes[24]; int nf; int x, y, ox, oy; u8 dir, guts; N steps; u8 boss_floor; N start_exp, start_gold, kills; int style; u8 blessed; } Dive;
extern Dive D; extern u8 diving; extern Ev ev[24]; extern int nev;
void dive_new(int d); void dive_enter(N f); void dive_place(void); N dive_lv(void); int tile(int x, int y); int obj_at(int x, int y); int foe_at(int x, int y); void look(void); extern u8 map_rev; void reveal_map(void); void dive_step(int dir); N dive_tier(void); void obj_add(int x, int y, int k, int a, int b); void foe_del(int i); const i16 *route(int x, int y); int core_drop_lv(N lv); int give_item(int i);
/* ---- town。文を返す。だめなら terr=1 */
extern int terr; N sell_rate(N v); void craft_cost(int t, N *o, N *j, N *g); char *craft(int kind, int t); void plus_cost(const Gear *g, N *o, N *j, N *m); char *strengthen(int slot, int bag); char *melt(int i); void back_cores(const Gear *g); char *sell_gear(int i); int shop_gear(int k, Gear *g); char *buy_gear(const Gear *g); char *buy_item(int i); N bag_price(void); char *buy_bag(void);
char *brew(int k); N fuse_cost(int l); char *fuse(int k, int l); char *invest(int p); char *up_text(int p, int l); N inn_price(void); int inn_sleep(void); char *eat(int m); void come_home(void); void faint(N *g, N *e);
/* ---- battle */
enum { I_ATK, I_CHARGE, I_BIG, I_GUARD, I_MAGIC, I_HEAL, I_POISON, I_SLEEP, I_SHOCK, I_FLEE, I_IDLE, I_STEAL, I_FUSE, I_BOOM, I_SUMMON, I_MIRROR, I_DRAIN };
typedef struct { int sp, var, tier; N lv, hp, maxhp, atk, def, spd, mag; int poison, sleep; u8 stun, guard, mirror, fuse, it, ia, weak; N t; u8 gone; N stolen; char label[44]; u8 big; } Enemy;
enum { F_NONE, F_HIT, F_MISS, F_EHEAL, F_DIE, F_GONE, F_PHIT, F_PMISS, F_PHEAL, F_CAST, F_SFX, F_JOIN }; typedef struct { char *text; u8 fx; int i; N d; u8 crit; } Note;
enum { A_ATTACK, A_TECH, A_SPELL, A_ITEM, A_GUARD, A_FLEE, A_SLEEP }; typedef struct { u8 k; int a, b, t; } Act;     /* a,b: 技・魔法とLv・道具  t: 相手 */
enum { GOING, WIN, LOSE, FLED };
typedef struct { Enemy en[4]; int ne; Note notes[40]; int nn; u8 out; int queue[10], nqu; Act act; u8 boss; N lv; u8 omen; N floor; u8 blessed; N turn; int d, duel; u8 poison; N asleep; u8 shock, guard, parry, clone; N rubber, mist, protect, reflect, focus; N first; u8 used_guts, boomed; N stolen_mat; struct { int sp, var, tier; N lv; } tally[40]; int nt; } Battle;
extern Battle B; void battle_new(int fi, int adv); void battle_begin(Act a); void battle_step(void); int alive(int *v); int is_alive(int i); void clear_notes(void); int it_icon(int it); const char *it_text(int it, int a); void spoils(int d, char **v, int *n); void use_item(int i, N *h, N *m);
/* ---- scenario */
typedef struct { int n; const char **v; } Pages; typedef struct { u8 kind; N a, b; const char *s, *t; } Cond; typedef struct { int n, c; Cond *of; } Need; typedef struct { int n; Need *v; } Needs;
typedef struct { u8 kind; N a, b, n; int d; N f; } Task; typedef struct { const char *name; int sp; N lv, hp, atk, def; int nm; int *mates; const char *word; } Duel; typedef struct { u8 kind, a, b, c; N n; } Reward; typedef struct { const char *name; u8 kind; N v; } Award;
typedef struct { const char *name, *client; u8 goal, extra; const char *text, *say, *hint, *rumor; Needs needs; Task task; Duel *duel; int nopt; const char *(*opt)[2]; Pages done; int nr; Reward *reward; } Step;
typedef struct { const char *name; Needs needs; Pages text; } Ending;
typedef struct { const char *id; u16 ver; const char *title, *author; u8 stars; int rec; N par; Pages intro; Needs needs; int ns; Step *steps; int ne; Ending *ends; Badge badge; Award award; int goal; char *arena; } Scn;
struct Run { Scn s; u8 *raw; unsigned len; N day; u8 open[24], done[24], choice[24]; N prog[24]; };
typedef struct { char *name; int n; char **v; } End;
struct Medal { char id[33], title[40]; u8 stars; Badge badge; u8 art[288]; char emblem[16], aname[40]; Award award; u8 grade; N day, best, times; End *ends[8]; int ne, all_ends; };
typedef struct { u8 *raw; unsigned len; char id[33], title[33]; u8 stars; int rec; } Entry; extern Entry lib[32]; extern int nlib; extern const char *scn_bad; 
#define MIN_RANK 5
#define ANYWHERE 255
enum { C_RANK, C_LV, C_BOSS, C_QUESTS, C_KILLS, C_ABYSS, C_TOWN, C_CLEARED, C_CLEARS, C_DAY, C_STEP, C_CHOICE, C_ENDING };
enum { TK_HUNT, TK_ANY, TK_VARIANT, TK_CHEST, TK_FLOOR, TK_BOSS, TK_FIND, TK_DUEL, TK_TALK, TK_CHOICE, TK_GOLD, TK_GOO, TK_GEM, TK_HERB, TK_ORE, TK_CORE, TK_ITEM, TK_GEAR };
enum { R_GOLD, R_GP, R_ITEM, R_ORE, R_GEM, R_CORE, R_GEAR }; enum { V_OPEN, V_HINT, V_DONE, V_HIDDEN };
int guild_lv(int stars); const char *cond_text(const Scn *s, const Cond *c); char *step_goal(const Step *q); int step_deliver(const Step *q); char *step_reward(const Step *q); char *reward_text(const Reward *r); char *award_text(const Award *a); void award_apply(const Award *a, Mods *m);
int scn_parse(Scn *s, const u8 *p, unsigned n); void scn_free(Scn *s); Scn *lib_scn(int i); int lib_add(u8 *raw, unsigned len); void lib_clear(void); int lib_find(const char *id);
int met(const Run *r, const Cond *c); int need(const Run *r, const Need *n); int can_start(const Scn *s); Medal *medal(const char *id); int view(const Run *r, int i); N run_days(const Run *r); N run_have(const Run *r, int i); void toward(const Run *r, int *a, int *b); int finished(const Run *r); int pick_gear(const Task *t);
int scn_start(int i); void give_up(void); void on_kill(int sp, int var, int d, int duel); void on_floor(int d, N f); void on_chest(int d); void on_visit(int p); void on_reach(int i); int hand_in(int i); void choose(int i, int k); int take_news(void); void news(const char *s); int rumors(const char **v, int cap); void tell_posted(void); int finish(End **e, int *isnew, int *up); extern const int LOOKS[6]; extern const char *const GRADE[4]; void medal_free(Medal *m); void end_free(End *e);
/* ---- save: 記録の並びは Rust 版と同じ(文字だけシフトJIS) */
typedef struct { u8 on; char name[34]; N lv; int rank; N day, dives, gold; u8 hard; } Head; extern Head heads[3]; typedef struct { u8 speed, bgm, se; } EVEN Opts; extern Opts opt;
typedef void (*Put)(int c); void player_write(Put f); int player_read(const u8 *p, u32 n); int save_slot(int s); int load_slot(int s); void del_slot(int s); void save_opt(void);
#endif
