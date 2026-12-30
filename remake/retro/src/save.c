/* 記録とディスク。
   ディスクはどれも 1024バイトx1232区画の FAT12。区画0:起動 1-4:FAT 5-10:一覧 11-:中身。
   SAVE.DAT は続いた区画に置く。0:設定とディスクの番号 / 記録 s の面 b は 1+(s*2+b)*48 から、頭1つ + 中身47。
   中身を書き終えてから頭を書くので、途中で止まっても前の面が残る */
#include "ui.h"
#ifndef DRV_BASE
#define DRV_BASE 1
#endif
#define BANK 48
#define SAVE_SECS (1 + 6 * BANK)
Head heads[3]; Opts opt = {1, 7, 8}; u8 user_in; static u8 sb[1024]; static u16 ubase; static u32 uid; static struct { u16 seq; u8 bank, on; u32 len, sum; } now[3];
#define UD (drives > 1 ? boot_drv ^ 1 : boot_drv)
enum { DK_NONE, DK_PROG, DK_USER, DK_SCN, DK_OTHER };
static int rdsec(int d, u16 s, int n, void *b) { int i; for (i = 0; i < 3; i++) if (!hw_disk(d, 0, s, n, b)) return 1; return 0; }
static int kind(int d) { int i, k; if (!rdsec(d, 1, 1, sb)) return DK_NONE; if (sb[0] != 0xFE || sb[1] != 0xFF) return DK_OTHER; for (i = 5; i < 11; i++) { if (!rdsec(d, i, 1, sb)) return DK_NONE; for (k = 0; k < 1024; k += 32) { const u8 *e = sb + k; if (!e[0]) return DK_OTHER; if (e[0] == 0xE5 || e[11] & 0x18) continue; if (!mcmp(e, "SLIME   SYS", 11)) return DK_PROG; if (!mcmp(e, "SAVE    DAT", 11)) { ubase = (u16)(9 + (e[26] | e[27] << 8)); return DK_USER; } if (!mcmp(e + 8, "SLJ", 3)) return DK_SCN; } } return DK_OTHER; }
/* 何もないユーザディスクを作る。物理フォーマットは済んでいること */
static int wrsec(u16 s) { int r = hw_disk(UD, 1, s, 1, sb); if (r) r = hw_disk(UD, 1, s, 1, sb); return r; }
static void put16(int o, unsigned v) { sb[o] = (u8)v; sb[o + 1] = (u8)(v >> 8); }
static int make_user(void) {
    static const u8 BPB[30] = {0xEB, 0x1C, 0x90, 'S', 'L', 'I', 'M', 'E', '2', ' ', ' ', 0, 4, 1, 1, 0, 2, 192, 0, 0xD0, 4, 0xFE, 2, 0, 8, 0, 2, 0, 0, 0}; int i, f, r; unsigned c; mset(sb, 0, 1024); mcpy(sb, BPB, 30); sb[30] = 0xEB; sb[31] = 0xFE; if ((r = wrsec(0)) != 0) return r;
    for (f = 0; f < 4; f++) { mset(sb, 0, 1024); if (!(f & 1)) { sb[0] = 0xFE; sb[1] = sb[2] = 0xFF; for (c = 2; c < SAVE_SECS + 2; c++) { unsigned v = c == SAVE_SECS + 1 ? 0xFFF : c + 1, o = c * 3 / 2; if (c & 1) sb[o] |= (u8)(v << 4), sb[o + 1] = (u8)(v >> 4); else sb[o] = (u8)v, sb[o + 1] = (u8)(v >> 8); } } if ((r = wrsec(1 + f)) != 0) return r; }
    for (i = 6; i > 0; i--) { mset(sb, 0, 1024); if (i == 1) { u32 n = (u32)SAVE_SECS * 1024; mcpy(sb, "SAVE    DAT", 11); sb[11] = 0x20; put16(24, 0x21); put16(26, 2); put16(28, (unsigned)(n & 0xFFFF)); put16(30, (unsigned)(n >> 16)); } else { mset(sb, 0, 1024); } if (i == 1) for (c = 0; c < 6; c++) { u8 k[32]; mcpy(k, sb, 32); mset(sb, 0, 1024); if ((r = wrsec((u16)(11 + 1 + c * BANK))) != 0) return r; if (!c && (r = wrsec(11)) != 0) return r; mcpy(sb, k, 32); } if ((r = wrsec((u16)(4 + i))) != 0) return r; } return 0; }
static const char *where(void) { return fm("ドライブ%d", UD + DRV_BASE); }
static void put32(int o, u32 v) { put16(o, (unsigned)(v & 0xFFFF)); put16(o + 2, (unsigned)(v >> 16)); }
static u32 get32(int o) { return sb[o] | (u32)sb[o + 1] << 8 | (u32)sb[o + 2] << 16 | (u32)sb[o + 3] << 24; }
/* 区画0: "SDOP" 番号4 速さ 音楽 効果音 */
static int put_opt(void) { mset(sb, 0, 1024); mcpy(sb, "SDOP", 4); put32(4, uid); sb[8] = opt.speed; sb[9] = opt.bgm; sb[10] = opt.se; return wrsec(ubase); }
static void head_read(int s) {
    int b, i; Head *h = &heads[s]; h->on = 0; now[s].on = 0; now[s].bank = 1; now[s].seq = 0; for (b = 0; b < 2; b++) { u16 q; if (!rdsec(UD, (u16)(ubase + 1 + (s * 2 + b) * BANK), 1, sb) || mcmp(sb, "SDSV", 4) || fsum(SUM0, sb, 80) != get32(80)) continue; q = (u16)(sb[4] | sb[5] << 8); if (now[s].on && (i16)(q - now[s].seq) <= 0) continue;
        now[s].on = 1; now[s].seq = q; now[s].bank = (u8)b; now[s].len = get32(8); now[s].sum = get32(12); h->on = 1; for (i = 0; i < 34; i++) h->name[i] = (char)sb[16 + i]; h->name[33] = 0; h->hard = sb[50]; h->rank = sb[51] % 10; h->lv = (N)get32(52); h->day = (N)get32(56); h->dives = (N)get32(60); h->gold = (N)get32(64); } }
void heads_scan(void) {
    int s; user_in = 0; for (s = 0; s < 3; s++) heads[s].on = now[s].on = 0; hw_ready(UD); if (kind(UD) != DK_USER) return; user_in = 1; if (!rdsec(UD, ubase, 1, sb)) return; uid = 0; if (!mcmp(sb, "SDOP", 4)) { uid = get32(4); opt.speed = sb[8] & 3; opt.bgm = MIN(sb[9], 10); opt.se = MIN(sb[10], 10); hw_vol(opt.bgm, opt.se); } for (s = 0; s < 3; s++) head_read(s); }
void heads_poll(void) { if (T % 32 == 0 && hw_ready(UD)) heads_scan(); }
/* ユーザディスクが入っているのを確かめる。入っていなければ頼む。あきらめたら 0 */
static int user_disk(void) {
    for (;;) { int k = kind(UD), r; if (k == DK_USER) { if (!rdsec(UD, ubase, 1, sb)) continue; if (mcmp(sb, "SDOP", 4) || !get32(4)) { uid = seed ^ (u32)hw_ticks() << 16 | 1; put_opt(); heads_scan(); return 1; } if (get32(4) == uid) return user_in = 1; if (!uid) { heads_scan(); return 1; } if (modal("さっきまでとは べつのユーザディスクです。このディスクの記録は 書きかわるかもしれません。", "このディスクを使う", "入れかえる", 1) == 0) { heads_scan(); return 1; } }
        else if (k == DK_OTHER) { if (!modal(fm("%sのディスクは、ユーザディスクではありません。\nいまの中身をすべて消して、ユーザディスクにしますか？", where()), "消して、ユーザディスクにする", "しない", 1) && !modal("ほんとうに消しますか？ もとには もどせません。", "消す", "やめる", 1)) { r = make_user(); if (r) modal(r == 2 ? "書きこみ禁止になっています。" : "うまく書きこめませんでした。\nフォーマットずみのディスクを使ってください。", "わかった", 0, 0); else { uid = 0; for (r = 0; r < 3; r++) now[r].on = 0; } continue; } }
        if (modal(fm("ユーザディスクを %sに入れてください。", where()), "入れた", "記録しないで つづける", 0)) return 0; } }
void save_opt(void) { hw_vol(opt.bgm, opt.se); if (user_in && !user_disk()) return; if (user_in) put_opt(); }

/* ---- 並び。Rust 版と同じ */
static Put pf; static void w16(unsigned v) { pf((int)(v & 255)); pf((int)(v >> 8 & 255)); } static void w32(u32 v) { w16((unsigned)(v & 0xFFFF)); w16((unsigned)(v >> 16 & 0xFFFF)); } static void wi(N v) { w32((u32)v); } static void ws(const char *s) { w16(slen(s)); while (*s) pf((u8)*s++); }
static void wn(const N *v, int n) { while (n--) wi(*v++); } static void wb(const u8 *v, int n) { while (n--) pf(*v++); }
static void wg(const Gear *g) { int i; pf(g->kind); pf(g->tier); pf(g->plus); pf(g->affix); w16(g->n); for (i = 0; i < g->n; i++) { pf(g->l[i] > 0); if (g->l[i]) pf(g->k[i]), pf(g->l[i]); } }
void player_write(Put f) {
    int i, j, k; pf = f; ws(P.name); pf(P.girl); pf(P.hard); wn(&P.lv, 14); w32(P.rank); wn(P.mastery, 5); w16(P.np); wb(P.perks, P.np); wi(P.pending_lv); for (i = 0; i < 3; i++) { pf(P.worn[i]); if (P.worn[i]) wg(&P.equip[i]); } w16(P.nbag); for (i = 0; i < P.nbag; i++) wg(&P.bag[i]); wn(P.items, N_ITEMS); wi(P.bag_size); wb(P.cores[0], N_CORES * 5); wb(P.core_seen, N_CORES);
    wn(P.ore, 8); wb(P.ore_seen, 8); wi(P.goo); wi(P.gem); wn(P.herb, 3); wn(P.kills, N_SPECIES); wi(P.shiny); wn(P.boss, 9); wi(P.abyss); pf(P.cleared); wb(P.town, 5); wb(P.omens, N_DUNGEONS); pf(P.meal); pf(P.meal_ready);
    w16(P.nq); for (i = 0; i < P.nq; i++) { const Quest *q = &P.quests[i]; pf(q->kind); w32(q->a); wi(q->n); wi(q->prog); w32(q->d); wi(q->limit); wi(q->gold); wi(q->gp); pf(q->r0); pf(q->r1); pf(q->taken); pf(q->client); } wi(P.quest_done); wi(P.rescued); wb(P.titles, N_TITLES); pf(P.title); wn(&P.sleeps, 6); pf(P.in_dive); w32(P.seed); wi(P.best_dmg);
    pf(P.run != 0); if (P.run) { const Run *r = P.run; k = r->s.ns; w16(r->len); for (j = 0; j < (int)r->len; j++) pf(r->raw[j]); wi(r->day); w16(k); wb(r->open, k); w16(k); wb(r->done, k); w16(k); wn(r->prog, k); w16(k); wb(r->choice, k); }
    w16(P.nmedal); for (i = 0; i < P.nmedal; i++) { const Medal *m = P.medals[i]; ws(m->id); ws(m->title); pf(m->stars); pf(m->badge.shape); pf(m->badge.c1); pf(m->badge.c2); ws(m->emblem); if (m->badge.art) w16(288), wb(m->art, 288); else w16(0); ws(m->aname); pf(m->award.kind); wi(m->award.v); pf(m->grade); wi(m->day); wi(m->best); wi(m->times); w16(m->ne); for (j = 0; j < m->ne; j++) { const End *e = m->ends[j]; ws(e->name); w16(e->n); for (k = 0; k < e->n; k++) ws(e->v[k]); } w32(m->all_ends); }
    w32(P.wear); w16(P.nnews); for (i = 0; i < P.nnews; i++) ws(P.news[i]); w16(P.ntold); for (i = 0; i < P.ntold; i++) ws(P.told[i]); }
static Rd *R_; static void rs_(char *d, int cap) { unsigned n = r16(R_), i; if (n >= (unsigned)cap) R_->bad = 1; for (i = 0; i < n && !R_->bad; i++) d[i] = (char)r8(R_); d[R_->bad ? 0 : n] = 0; } static void rn(N *v, int n) { while (n--) *v++ = ri(R_); } static void rb(u8 *v, int n) { while (n--) *v++ = r8(R_); }
static char *rdup(void) { unsigned n = r16(R_), i; char *d; if (n > 3000 || R_->bad || !(d = mem_get(n + 1))) { R_->bad = 1; return 0; } for (i = 0; i < n; i++) d[i] = (char)r8(R_); d[n] = 0; return d; }
static int rc(int max) { int n = r16(R_); if (n < 0 || n > max) { R_->bad = 1; return 0; } return n; }
static void rg(Gear *g) { int i; mset(g, 0, sizeof *g); g->kind = r8(R_); g->tier = r8(R_); g->plus = r8(R_); g->affix = r8(R_); g->n = (u8)rc(3); for (i = 0; i < g->n; i++) if (r8(R_)) g->k[i] = r8(R_), g->l[i] = r8(R_); if (g->kind > 6 || g->tier > 7 || g->affix > 12) R_->bad = 1, g->kind = 0; }
int player_read(const u8 *p, u32 n) {
    Rd rr; int i, j, k, c; R_ = &rr; rr.p = p; rr.e = p + n; rr.bad = 0; player_clear(); rs_(P.name, sizeof P.name); P.girl = r8(&rr); P.hard = r8(&rr); rn(&P.lv, 14); P.rank = (int)r32(&rr); rn(P.mastery, 5); P.np = rc(16); rb(P.perks, P.np); P.pending_lv = ri(&rr); for (i = 0; i < 3; i++) if ((P.worn[i] = r8(&rr)) != 0) rg(&P.equip[i]); P.nbag = rc(BAG_MAX); for (i = 0; i < P.nbag; i++) rg(&P.bag[i]); rn(P.items, N_ITEMS); P.bag_size = ri(&rr); rb(P.cores[0], N_CORES * 5); rb(P.core_seen, N_CORES);
    rn(P.ore, 8); rb(P.ore_seen, 8); P.goo = ri(&rr); P.gem = ri(&rr); rn(P.herb, 3); rn(P.kills, N_SPECIES); P.shiny = ri(&rr); rn(P.boss, 9); P.abyss = ri(&rr); P.cleared = r8(&rr); rb(P.town, 5); rb(P.omens, N_DUNGEONS); P.meal = r8(&rr); P.meal_ready = r8(&rr);
    P.nq = rc(Q_MAX); for (i = 0; i < P.nq; i++) { Quest *q = &P.quests[i]; q->kind = r8(&rr); q->a = (int)r32(&rr); q->n = ri(&rr); q->prog = ri(&rr); q->d = (int)r32(&rr); q->limit = ri(&rr); q->gold = ri(&rr); q->gp = ri(&rr); q->r0 = r8(&rr); q->r1 = r8(&rr); q->taken = r8(&rr); q->client = r8(&rr); } P.quest_done = ri(&rr); P.rescued = ri(&rr); rb(P.titles, N_TITLES); P.title = r8(&rr); rn(&P.sleeps, 6); P.in_dive = r8(&rr); P.seed = r32(&rr); P.best_dmg = ri(&rr);
    if (r8(&rr) && !rr.bad) { Run *r = mem_get(sizeof(Run)); unsigned len = r16(&rr); u8 *raw = len <= (u32)(rr.e - rr.p) ? mem_get(len) : 0; if (!r || !raw) { mem_free(r); mem_free(raw); goto bad; } mset(r, 0, sizeof *r); rb(raw, len); if (!scn_parse(&r->s, raw, len)) { mem_free(raw); mem_free(r); goto bad; } r->raw = raw; r->len = len; P.run = r; r->day = ri(&rr); k = r->s.ns; if (rc(24) != k) goto bad; rb(r->open, k); if (rc(24) != k) goto bad; rb(r->done, k); if (rc(24) != k) goto bad; rn(r->prog, k); if (rc(24) != k) goto bad; rb(r->choice, k); }
    c = rc(LEN(P.medals)); for (i = 0; i < c && !rr.bad; i++) { Medal *m = mem_get(sizeof(Medal)); if (!m) goto bad; mset(m, 0, sizeof *m); P.medals[P.nmedal++] = m; rs_(m->id, sizeof m->id); rs_(m->title, sizeof m->title); m->stars = r8(&rr); m->badge.shape = r8(&rr) & 7; m->badge.c1 = r8(&rr) & 15; m->badge.c2 = r8(&rr) & 15; rs_(m->emblem, sizeof m->emblem); m->badge.spr = m->emblem[0] ? spr_id(m->emblem) : -1; if (m->badge.spr >= N_SMALL) m->badge.spr = -1; k = rc(288); if (k == 288) rb(m->art, 288), m->badge.art = m->art; else if (k) goto bad; rs_(m->aname, sizeof m->aname); m->award.name = m->aname; m->award.kind = r8(&rr); m->award.v = ri(&rr); m->grade = r8(&rr) & 3; m->day = ri(&rr); m->best = ri(&rr); m->times = ri(&rr);
        k = rc(8); for (j = 0; j < k && !rr.bad; j++) { End *e = mem_get(sizeof(End)); int q, z; if (!e) goto bad; mset(e, 0, sizeof *e); m->ends[m->ne++] = e; e->name = rdup(); z = rc(12); if (!(e->v = mem_get(z * sizeof(char *) + 1))) goto bad; for (q = 0; q < z && !rr.bad; q++) if ((e->v[e->n] = rdup()) != 0) e->n++; } m->all_ends = (int)r32(&rr); }
    P.wear = (int)r32(&rr); c = rc(LEN(P.news)); for (i = 0; i < c && !rr.bad; i++) if ((P.news[P.nnews] = rdup()) != 0) P.nnews++; P.ntold = rc(LEN(P.told)); for (i = 0; i < P.ntold; i++) rs_(P.told[i], 33); if (!rr.bad && rr.p == rr.e && P.rank >= 0 && P.rank < 10 && P.title < N_TITLES && P.wear >= 0 && P.wear <= P.nmedal) return 1;
bad: player_clear(); return 0; }

/* ---- 記録する・読む */
static u32 blen, bsum; static u16 bsec; static int bn, berr; static u8 bb[1024];
static void p_sum(int c) { bb[bn++] = (u8)c; if (bn == 1024) bsum = fsum(bsum, bb, 1024), bn = 0; blen++; }
static void flush(void) { if (!berr) { int r = hw_disk(UD, 1, bsec, 1, bb); if (r == 1) r = hw_disk(UD, 1, bsec, 1, bb); berr = r; } bsec++; bn = 0; }
static void p_sec(int c) { bb[bn++] = (u8)c; if (bn == 1024) flush(); }
static void set_head(int s) { Head *h = &heads[s]; h->on = 1; scpy(h->name, P.name, sizeof h->name); h->lv = P.lv; h->rank = P.rank; h->day = P.day; h->dives = P.dives; h->gold = P.gold; h->hard = P.hard; }
int save_slot(int s) {
    int b, i; u16 at, q; blen = 0; bsum = SUM0; bn = 0; player_write(p_sum); bsum = fsum(bsum, bb, bn); if (user_in && now[s].on && now[s].len == blen && now[s].sum == bsum && !hw_ready(UD)) return 1; if (blen > (u32)(BANK - 1) * 1024) return 0;
    for (;;) { if (!user_disk()) return 0; b = now[s].on ? now[s].bank ^ 1 : 0; q = (u16)(now[s].on ? now[s].seq + 1 : 1); at = (u16)(ubase + 1 + (s * 2 + b) * BANK); bsec = at + 1; bn = berr = 0; player_write(p_sec); if (bn) flush();
        if (!berr) { set_head(s); mset(sb, 0, 1024); mcpy(sb, "SDSV", 4); put16(4, q); put32(8, blen); put32(12, bsum); for (i = 0; i < 34; i++) sb[16 + i] = (u8)heads[s].name[i]; sb[50] = P.hard; sb[51] = (u8)P.rank; put32(52, (u32)P.lv); put32(56, (u32)P.day); put32(60, (u32)P.dives); put32(64, (u32)P.gold); put32(80, fsum(SUM0, sb, 80)); berr = wrsec(at); }
        if (!berr) { now[s].on = 1; now[s].bank = (u8)b; now[s].seq = q; now[s].len = blen; now[s].sum = bsum; hw_ready(UD); return 1; } if (modal(berr == 2 ? "ユーザディスクが 書きこみ禁止になっています。" : "ユーザディスクに うまく書きこめませんでした。", "もういちど", "記録しないで つづける", 0)) return 0; } }
int load_slot(int s) {
    int t, b; if (!user_disk()) return 0; for (t = 0; t < 2; t++) { u32 n, sum; u8 *d; int k, ok; b = now[s].bank ^ t; if (!rdsec(UD, (u16)(ubase + 1 + (s * 2 + b) * BANK), 1, sb) || mcmp(sb, "SDSV", 4) || fsum(SUM0, sb, 80) != get32(80)) continue; n = get32(8); sum = get32(12); k = (int)((n + 1023) >> 10); if (k >= BANK || !(d = mem_get((u32)k << 10))) continue; ok = rdsec(UD, (u16)(ubase + 2 + (s * 2 + b) * BANK), k, d) && fsum(SUM0, d, (unsigned)n) == sum && player_read(d, n); mem_free(d); if (ok) return 1; } return 0; }
void del_slot(int s) { int b; if (!user_disk()) return; mset(sb, 0, 1024); for (b = 0; b < 2; b++) wrsec((u16)(ubase + 1 + (s * 2 + b) * BANK)); heads[s].on = now[s].on = 0; }

/* ---- シナリオディスク */
int read_scn_disk(void) {
    static char badmsg[64]; static struct { u16 c; u32 n; } f[32]; int i, k, n = 0, ok = 0; u8 *fat, *d; while ((k = kind(UD)) != DK_SCN) if (modal(fm(k == DK_NONE ? "シナリオディスクを %sに入れてください。" : "%sのディスクに、シナリオがありません。\nシナリオディスクを入れてください。", where()), "入れた", "やめる", 0)) return 0;
    for (i = 5; i < 11; i++) { if (!rdsec(UD, i, 1, sb)) break; for (k = 0; k < 1024 && n < 32; k += 32) { const u8 *e = sb + k; if (!e[0]) i = 99, k = 9999; else if (e[0] != 0xE5 && !(e[11] & 0x18) && !mcmp(e + 8, "SLJ", 3)) f[n].c = (u16)(e[26] | e[27] << 8), f[n++].n = e[28] | (u32)e[29] << 8 | (u32)e[30] << 16 | (u32)e[31] << 24; } }
    lib_clear(); if (!(fat = mem_get(2048))) return 0; if (!rdsec(UD, 1, 2, fat)) { mem_free(fat); return 0; } scn_bad = 0;
    for (i = 0; i < n; i++) { unsigned c = f[i].c, g = 0; int m = (int)((f[i].n + 1023) >> 10), bad = 0; if (f[i].n > 48000UL || !(d = mem_get((u32)m << 10))) continue; for (k = 0; k < m && !bad; k++) { unsigned o = c * 3 / 2; if (c < 2 || c > 1222 || !rdsec(UD, (u16)(9 + c), 1, d + g)) { bad = 1; break; } g += 1024; c = c & 1 ? fat[o] >> 4 | fat[o + 1] << 4 : fat[o] | (fat[o + 1] & 15) << 8; } if (bad) mem_free(d); else ok += lib_add(d, (unsigned)f[i].n); }
    mem_free(fat); hw_ready(UD); if (ok < n) scpy(badmsg, fm("読めないシナリオが %d個ありました。", n - ok), sizeof badmsg), scn_bad = badmsg; return ok; }
