//! 一画面ダンジョンの生成と、歩く・見る・敵が動く処理。表示には依存しない。
use crate::{data::*, player::*, quest, rng::Rng, scenario};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};
pub const N: i32 = 16;
pub const FLOOR: u8 = 0; pub const WALL: u8 = 1; pub const HAZARD: u8 = 2; pub const DOWN: u8 = 3; pub const UP: u8 = 4;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Obj { Chest, Mimic, BigChest, Opened, Herb(u8), Fountain, Dry, Stone, Lost, /** シナリオの探しもの: 依頼の番号, 見た目 */ Tale(u8, u8) }
#[derive(Clone)]
pub struct Foe { pub x: i32, pub y: i32, pub ox: i32, pub oy: i32, pub sp: usize, pub var: usize, pub awake: bool, pub boss: bool, pub mates: Vec<usize>, /** シナリオの決闘 */ pub duel: Option<usize> }
#[derive(Clone, Debug)]
pub enum Ev { Msg(String), Sfx(&'static str), Battle(usize, i32), /** 0:下り 1:町へ */ Stairs(u8), Ko, Warped }
#[derive(Clone)]
pub struct Dive {
    pub d: usize, pub floor: i32, pub omen: u8, pub map: [u8; 256], pub seen: [bool; 256], pub vis: [bool; 256], pub objs: Vec<(i32, i32, Obj)>, pub foes: Vec<Foe>,
    pub x: i32, pub y: i32, pub ox: i32, pub oy: i32, pub dir: u8, pub guts: bool, pub steps: i32, pub boss_floor: bool, pub start_exp: i32, pub start_gold: i32, pub kills: i32, pub style: usize, pub blessed: bool,
}
const DIRS: [(i32, i32); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
fn ix(x: i32, y: i32) -> usize { (y * N + x) as usize }
fn inside(x: i32, y: i32) -> bool { x >= 0 && y >= 0 && x < N && y < N }

fn cave(r: &mut Rng) -> [u8; 256] {
    let mut m = [WALL; 256];
    for y in 1..N - 1 { for x in 1..N - 1 { m[ix(x, y)] = r.pct(41) as u8; } }
    for _ in 0..2 {
        let o = m;
        for y in 1..N - 1 { for x in 1..N - 1 { let mut c = 0; for dy in -1..=1 { for dx in -1..=1 { c += (o[ix(x + dx, y + dy)] == WALL) as i32; } } m[ix(x, y)] = (c >= 5) as u8; } }
    }
    m
}
fn rooms(r: &mut Rng) -> [u8; 256] {
    let mut m = [WALL; 256]; let mut cs: Vec<(i32, i32)> = vec![];
    for gy in 0..3 { for gx in 0..3 {
        if cs.len() > 3 && r.pct(20) { continue; }
        let (w, h) = (r.range(2, 4), r.range(2, 4)); let (x, y) = (1 + gx * 5 + r.below(5 - w), 1 + gy * 5 + r.below(5 - h));
        for j in y..(y + h).min(N - 1) { for i in x..(x + w).min(N - 1) { m[ix(i, j)] = FLOOR; } } cs.push((x + w / 2, y + h / 2));
    } }
    let link = |m: &mut [u8; 256], a: (i32, i32), b: (i32, i32), r: &mut Rng| {
        let (mut x, mut y) = (a.0.min(N - 2), a.1.min(N - 2)); let (bx, by) = (b.0.min(N - 2), b.1.min(N - 2)); let h = r.pct(50);
        while (x, y) != (bx, by) { m[ix(x, y)] = FLOOR; if (h && x != bx) || y == by { x += (bx - x).signum() } else { y += (by - y).signum() } } m[ix(x, y)] = FLOOR;
    };
    for i in 1..cs.len() { let near = (0..i).min_by_key(|j| (cs[*j].0 - cs[i].0).abs() + (cs[*j].1 - cs[i].1).abs()).unwrap(); link(&mut m, cs[i], cs[near], r); }
    for _ in 0..2 { let a = *r.pick(&cs); let b = *r.pick(&cs); if (a.0 - b.0).abs() + (a.1 - b.1).abs() < 9 { link(&mut m, a, b, r); } }
    m
}
/// 起点からの距離。届かない所は-1
pub fn distances(m: &[u8; 256], sx: i32, sy: i32) -> [i32; 256] {
    let mut d = [-1; 256]; let mut q = vec![(sx, sy)]; d[ix(sx, sy)] = 0; let mut h = 0;
    while h < q.len() { let (x, y) = q[h]; h += 1; for (dx, dy) in DIRS { let (a, b) = (x + dx, y + dy); if inside(a, b) && m[ix(a, b)] != WALL && d[ix(a, b)] < 0 { d[ix(a, b)] = d[ix(x, y)] + 1; q.push((a, b)); } } }
    d
}
pub fn is_boss_floor(d: usize, f: i32) -> bool { if d == 7 { f % 10 == 0 } else { f == DUNGEON[d].floors } }

impl Dive {
    pub fn new(d: usize, p: &mut Player, r: &mut Rng) -> Self {
        let mut v = Dive { d, floor: 1, omen: p.omens[d], map: [WALL; 256], seen: [false; 256], vis: [false; 256], objs: vec![], foes: vec![], x: 1, y: 1, ox: 1, oy: 1, dir: 0, guts: false, steps: 0, boss_floor: false, start_exp: p.drops, start_gold: p.gold, kills: 0, style: 0, blessed: false };
        p.dives += 1; v.enter(1, p, r); v
    }
    pub fn lv(&self) -> i32 { if self.d == 7 { 42 + (self.floor - 1) * 2 / 3 } else { DUNGEON[self.d].lv + self.floor - 1 } }
    pub fn tile(&self, x: i32, y: i32) -> u8 { if inside(x, y) { self.map[ix(x, y)] } else { WALL } }
    pub fn at(&self, x: i32, y: i32) -> Option<usize> { self.objs.iter().position(|o| o.0 == x && o.1 == y) }
    pub fn foe_at(&self, x: i32, y: i32) -> Option<usize> { self.foes.iter().position(|o| o.x == x && o.y == y) }

    pub fn enter(&mut self, floor: i32, p: &mut Player, r: &mut Rng) {
        self.floor = floor; self.seen = [false; 256]; self.objs.clear(); self.foes.clear(); self.boss_floor = is_boss_floor(self.d, floor); self.blessed = false;
        self.style = if self.d == 7 { ((floor - 1) / 5 % 4) as usize } else { DUNGEON[self.d].style };
        quest::on_floor(p, self.d, floor); scenario::on_floor(p, self.d, floor); if self.d == 7 { p.abyss = p.abyss.max(floor); }
        if self.boss_floor { self.gen_boss(p, r); } else { self.gen(p, r); }
        self.place(p, r);
        self.ox = self.x; self.oy = self.y; self.look(p);
    }
    /// シナリオの探しものと決闘の相手を、まだ出ていなければこの階に置く。途中で依頼が出てきたときにも呼ぶ
    pub fn place(&mut self, p: &Player, r: &mut Rng) {
        let Some(run) = &p.ex.0.run else { return }; if self.boss_floor { return; }
        for (i, q) in run.s.0.steps.iter().enumerate() {
            let t = &q.task; if !run.open[i] || run.done[i] || t.d as usize != self.d || t.f != self.floor || !matches!(t.kind, scenario::T_FIND | scenario::T_DUEL) { continue; } let duel = t.kind == scenario::T_DUEL;
            if self.foes.iter().any(|f| f.duel == Some(i)) || self.objs.iter().any(|o| matches!(o.2, Obj::Tale(k, _) if k as usize == i)) { continue; }
            let d = self.route(self.x, self.y); let free = |k: &usize| { let (x, y) = (*k as i32 % N, *k as i32 / N); self.map[*k] == FLOOR && d[*k] >= 1 && self.at(x, y).is_none() && self.foe_at(x, y).is_none() };
            // 決闘の相手は動かないので、道をふさがない所に立たせる
            let all = distances(&self.map, self.x, self.y).iter().filter(|v| **v >= 0).count(); let open = |k: &usize| { let mut m = self.map; m[*k] = WALL; distances(&m, self.x, self.y).iter().filter(|v| **v >= 0).count() + 1 == all };
            let v: Vec<usize> = (0..256).filter(free).collect(); let far: Vec<usize> = v.iter().copied().filter(|k| d[*k] >= 5 && (!duel || open(k))).collect(); let v = if far.is_empty() { v } else { far }; if v.is_empty() { continue; } let k = *r.pick(&v) as i32; let (x, y) = (k % N, k / N);
            if duel { self.foes.push(Foe { x, y, ox: x, oy: y, sp: q.duel.as_ref().map_or(0, |u| u.sp), var: 0, awake: false, boss: true, mates: vec![], duel: Some(i) }); } else { self.objs.push((x, y, Obj::Tale(i as u8, t.a as u8))); }
        }
    }
    /// 一歩動いた先。氷の床では止まるまで滑る。壁なら None
    pub fn slide(&self, x: i32, y: i32, dir: usize) -> Option<(i32, i32)> {
        let (dx, dy) = DIRS[dir]; let (mut x, mut y) = (x + dx, y + dy); if self.tile(x, y) == WALL { return None; }
        if DUNGEON[self.d].hazard == HZ_ICE { for _ in 0..14 { if self.tile(x, y) != HAZARD || self.tile(x + dx, y + dy) == WALL { break; } x += dx; y += dy; } }
        Some((x, y))
    }
    /// 滑りも考えた最短手順。(tx,ty)へ行く最初の向き
    pub fn route(&self, sx: i32, sy: i32) -> [i16; 256] {
        let mut d = [-1i16; 256]; let mut q = vec![(sx, sy)]; d[ix(sx, sy)] = 0; let mut h = 0;
        while h < q.len() { let (x, y) = q[h]; h += 1; for k in 0..4 { if let Some((a, b)) = self.slide(x, y, k) { if d[ix(a, b)] < 0 { d[ix(a, b)] = d[ix(x, y)] + 1; q.push((a, b)); } } } }
        d
    }
    fn gen_boss(&mut self, _p: &Player, r: &mut Rng) {
        let mut m = [WALL; 256]; for y in 2..14 { for x in 2..14 { m[ix(x, y)] = FLOOR; } }
        for (x, y) in [(4, 5), (11, 5), (4, 9), (11, 9)] { m[ix(x, y)] = WALL; if r.pct(50) { m[ix(x, y + 1)] = WALL; } }
        self.map = m; self.x = 7; self.y = 13; self.map[ix(7, 13)] = UP;
        let b = if self.d < 7 { self.d } else if self.floor == TRUE_BOSS_FLOOR { 7 } else { ((self.floor / 10 - 1) % 7) as usize };
        self.foes.push(Foe { x: 7, y: 4, ox: 7, oy: 4, sp: BOSS0 + b, var: 0, awake: false, boss: true, mates: vec![], duel: None });
    }
    fn gen(&mut self, p: &Player, r: &mut Rng) {
        let dg = &DUNGEON[self.d];
        let (sx, sy, dist) = loop {
            let m = if (self.style == 0) != r.pct(12) { cave(r) } else { rooms(r) };
            let fl: Vec<usize> = (0..256).filter(|i| m[*i] == FLOOR).collect(); if fl.is_empty() { continue; }
            let s = *r.pick(&fl) as i32; let d = distances(&m, s % N, s / N); let cnt = d.iter().filter(|x| **x >= 0).count();
            let far = d.iter().max().copied().unwrap_or(0); if cnt < 70 || far < 13 { continue; }
            self.map = m; for i in 0..256 { if d[i] < 0 { self.map[i] = WALL; } } break (s % N, s / N, d);
        };
        self.x = sx; self.y = sy; self.map[ix(sx, sy)] = UP;
        let far = *dist.iter().max().unwrap();
        let cand: Vec<usize> = (0..256).filter(|i| dist[*i] * 4 >= far * 3).collect(); let g = *r.pick(&cand); self.map[g] = DOWN;
        let mut free: Vec<usize> = (0..256).filter(|i| dist[*i] >= 2 && self.map[*i] == FLOOR).collect();
        let mut take = |r: &mut Rng, min: i32| -> Option<(i32, i32)> { for _ in 0..40 { if free.is_empty() { return None; } let k = r.below(free.len() as i32) as usize; if dist[free[k]] >= min { let i = free.swap_remove(k) as i32; return Some((i % N, i / N)); } } None };
        // 宝箱などは通路をふさがない場所に置く(上に乗れるので問題ない)
        let chests = r.range(1, 3) + if self.omen == 6 { 3 } else { 0 };
        for _ in 0..chests { if let Some((x, y)) = take(r, 4) { let mim = self.lv() >= 6 && r.pct(9); self.objs.push((x, y, if mim { Obj::Mimic } else { Obj::Chest })); } }
        for _ in 0..r.range(1, 3) + if self.omen == 7 { 5 } else { 0 } { if let Some((x, y)) = take(r, 2) { let k = r.weighted(&[50, 25, 25]) as u8; self.objs.push((x, y, Obj::Herb(k))); } }
        if r.pct(22) { if let Some((x, y)) = take(r, 4) { self.objs.push((x, y, Obj::Fountain)); } }
        if r.pct(14) { if let Some((x, y)) = take(r, 4) { self.objs.push((x, y, Obj::Stone)); } }
        if p.quests.iter().any(|q| q.taken && q.kind == quest::Q_LOST && q.d == self.d && q.prog == 0 && q.lost_floor() == self.floor) { if let Some((x, y)) = take(r, 7) { self.objs.push((x, y, Obj::Lost)); } }
        let foes = r.range(4, 6) + (self.lv() > 15) as i32 + if self.omen == 2 { 3 } else { 0 };
        for _ in 0..foes { if let Some((x, y)) = take(r, 5) { let f = self.roll_foe(x, y, r); self.foes.push(f); } }
        if dg.hazard != HZ_NONE {   // 仕掛け床はかたまりで置く
            for _ in 0..r.range(2, 4) { if let Some((x, y)) = take(r, 2) { let (mut a, mut b) = (x, y); for _ in 0..r.range(4, 9) { if self.map[ix(a, b)] == FLOOR && self.at(a, b).is_none() && (a - sx).abs() + (b - sy).abs() > 1 { self.map[ix(a, b)] = HAZARD; } let (dx, dy) = *r.pick(&DIRS); if self.tile(a + dx, b + dy) != WALL { a += dx; b += dy; } } if dg.hazard == HZ_WARP { break; } } }
            if dg.hazard == HZ_ICE { let d = self.route(sx, sy); let bad = (0..256).any(|i| self.map[i] != WALL && self.map[i] != HAZARD && d[i] < 0 && (self.map[i] == DOWN || self.at(i as i32 % N, i as i32 / N).is_some()));
                // 氷のせいで行けない場所ができたら、氷をやめる。どこからでも下り階段へ行けることも確かめる
                let back = (0..256usize).filter(|i| d[*i] >= 0).any(|i| self.route(i as i32 % N, i as i32 / N)[g] < 0); if bad || back { for t in &mut self.map { if *t == HAZARD { *t = FLOOR; } } } }
            if dg.hazard == HZ_WARP { let hs: Vec<usize> = (0..256).filter(|i| self.map[*i] == HAZARD).collect(); for (k, i) in hs.iter().enumerate() { if k % 3 != 0 { self.map[*i] = FLOOR; } } if let Some((x, y)) = take(r, 6) { self.map[ix(x, y)] = HAZARD; } }
        }
    }
    fn roll_foe(&self, x: i32, y: i32, r: &mut Rng) -> Foe {
        let t = DUNGEON[self.d].table; let w: Vec<i32> = t.iter().map(|x| x.1).collect(); let lv = self.lv();
        let sp = if r.pct(if self.omen == 3 { 28 } else { 6 }) { METAL } else if lv >= 10 && r.pct(if self.omen == 8 { 18 } else { 2 }) { JEWEL } else { t[r.weighted(&w)].0 };
        let var = if r.pct((5 + lv / 4).min(18) * if self.omen == 5 { 4 } else { 1 }) { if r.pct(8) { 5 } else { r.range(1, 4) as usize } } else { 0 };
        let mut mates = vec![];
        if !matches!(sp, METAL | JEWEL | GOLD) {
            let n = match lv { 1 => r.weighted(&[75, 25]), 2..=5 => r.weighted(&[50, 40, 10]), 6..=14 => r.weighted(&[30, 40, 25, 5]), _ => r.weighted(&[18, 37, 30, 15]) };
            for _ in 0..n { let s = if r.pct(45) { sp } else { t[r.weighted(&w)].0 }; mates.push(s); }
        }
        Foe { x, y, ox: x, oy: y, sp, var, awake: r.pct(45), boss: false, mates, duel: None }
    }
    pub fn sight(&self, p: &Player) -> i32 { (5 + p.mods().sight - if self.omen == 4 { 2 } else { 0 }).max(2) }
    fn clear_line(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        let (dx, dy) = ((x1 - x0).abs(), (y1 - y0).abs()); let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum()); let (mut x, mut y, mut e) = (x0, y0, dx - dy);
        loop { if (x, y) == (x1, y1) { return true; } if (x, y) != (x0, y0) && self.tile(x, y) == WALL { return false; } let e2 = 2 * e; if e2 > -dy { e -= dy; x += sx; } if e2 < dx { e += dx; y += sy; } }
    }
    pub fn look(&mut self, p: &Player) {
        let s = self.sight(p); self.vis = [false; 256];
        for y in 0..N { for x in 0..N { let (dx, dy) = (x - self.x, y - self.y); if dx * dx + dy * dy <= s * s + 1 && self.clear_line(self.x, self.y, x, y) { self.vis[ix(x, y)] = true; self.seen[ix(x, y)] = true; } } }
        if self.boss_floor { self.vis = [true; 256]; self.seen = [true; 256]; }
    }
    pub fn visible(&self, x: i32, y: i32) -> bool { self.vis[ix(x, y)] }
    pub fn known(&self, x: i32, y: i32) -> bool { self.seen[ix(x, y)] }
    pub fn reveal(&mut self) { self.seen = [true; 256]; }

    /// 一歩進む。0:下 1:上 2:右 3:左
    pub fn step(&mut self, dir: u8, p: &mut Player, r: &mut Rng) -> Vec<Ev> {
        let mut ev = vec![]; self.dir = dir; let (dx, dy) = DIRS[dir as usize]; self.ox = self.x; self.oy = self.y; for f in &mut self.foes { f.ox = f.x; f.oy = f.y; }
        let (nx, ny) = (self.x + dx, self.y + dy);
        if self.tile(nx, ny) == WALL { return ev; }
        if let Some(i) = self.foe_at(nx, ny) { let adv = if self.foes[i].awake || self.foes[i].boss { 0 } else { 1 }; ev.push(Ev::Battle(i, adv)); return ev; }
        if let Some(o) = self.at(nx, ny) { if self.objs[o].2 == Obj::Mimic { self.objs.remove(o); self.foes.push(Foe { x: nx, y: ny, ox: nx, oy: ny, sp: MIMIC, var: 0, awake: true, boss: false, mates: vec![], duel: None }); ev.push(Ev::Msg("宝箱は ミミックだった！".to_string())); ev.push(Ev::Battle(self.foes.len() - 1, -1)); return ev; } }
        self.x = nx; self.y = ny; self.steps += 1; p.steps += 1;
        self.arrive(p, r, &mut ev);
        if self.tile(self.x, self.y) == HAZARD && DUNGEON[self.d].hazard == HZ_ICE {   // 滑る
            for _ in 0..14 { let (a, b) = (self.x + dx, self.y + dy); if self.tile(self.x, self.y) != HAZARD || self.tile(a, b) == WALL || self.foe_at(a, b).is_some() || self.at(a, b).is_some_and(|o| self.objs[o].2 == Obj::Mimic) { break; } self.x = a; self.y = b; self.arrive(p, r, &mut ev); }
        }
        if p.has(12) && self.steps % 4 == 0 { p.heal(1 + p.lv / 10); }
        if p.meal == 5 && self.steps % 6 == 0 { p.heal(1 + p.lv / 12); }
        self.look(p);
        if p.hp <= 0 { ev.push(Ev::Ko); return ev; }
        if !ev.iter().any(|e| matches!(e, Ev::Stairs(_) | Ev::Warped)) { self.move_foes(p, r, &mut ev); }
        self.look(p); ev
    }
    fn arrive(&mut self, p: &mut Player, r: &mut Rng, ev: &mut Vec<Ev>) {
        let lv = self.lv();
        if let Some(o) = self.at(self.x, self.y) {
            let k = self.objs[o].2;
            match k {
                Obj::Chest | Obj::BigChest => { self.objs[o].2 = Obj::Opened; ev.push(Ev::Sfx("chest")); quest::on_chest(p); scenario::on_chest(p, self.d); for s in self.chest_loot(p, r, k == Obj::BigChest) { ev.push(Ev::Msg(s)); } }
                Obj::Herb(h) => { self.objs.remove(o); let n = r.range(1, 2) + (self.omen == 7) as i32; p.herb[h as usize] += n; ev.push(Ev::Sfx("pick")); ev.push(Ev::Msg(format!("{}を{}本つんだ。", HERB[h as usize], n))); }
                Obj::Fountain => { self.objs[o].2 = Obj::Dry; let d = p.derived(); p.heal(d.maxhp / 2); p.heal_mp(d.maxmp / 2); ev.push(Ev::Sfx("heal")); ev.push(Ev::Msg("澄んだ泉の水を飲んだ。 HPとMPが回復した。".to_string())); }
                Obj::Stone => { self.objs.remove(o); ev.push(Ev::Sfx("magic")); match r.below(3) { 0 => { self.reveal(); ev.push(Ev::Msg("石碑に地図が刻まれている。 この階の地形がわかった。".to_string())); } 1 => { self.blessed = true; ev.push(Ev::Msg("石碑が光った。 この階にいる間 力がわいてくる。".to_string())); } _ => { let e = 8 + lv * 5; p.drops += e; ev.push(Ev::Msg(format!("古い武勇伝を読んだ。 経験のしずく+{}", e))); } } }
                Obj::Lost => { self.objs.remove(o); quest::on_lost(p, self.d); ev.push(Ev::Sfx("quest")); ev.push(Ev::Msg("迷子を見つけた！ 帰り道を教えてあげた。".to_string())); }
                Obj::Tale(i, _) => { self.objs.remove(o); ev.push(Ev::Sfx("quest")); scenario::on_reach(p, i as usize); }
                _ => {}
            }
        }
        match self.tile(self.x, self.y) {
            DOWN => ev.push(Ev::Stairs(0)), UP => ev.push(Ev::Stairs(1)),
            HAZARD => { let safe = p.has(15); let mx = p.derived().maxhp; match DUNGEON[self.d].hazard {
                HZ_LAVA if !safe => { let d = (mx * 4 / 100).max(1) * (100 - p.mods().res[1].min(100)) / 100; if d > 0 { p.hp = (p.hp - d).max(1); ev.push(Ev::Sfx("hurt")); } }
                HZ_SPIKE if !safe => { p.hp = (p.hp - (mx * 5 / 100).max(1)).max(1); ev.push(Ev::Sfx("hurt")); }
                HZ_POISON if !safe => { let d = (mx * (100 - p.mods().res_poison.min(100)) / 100 * 5 / 100).max(0); if d > 0 { p.hp = (p.hp - d).max(1); ev.push(Ev::Sfx("hurt")); } }
                // 右足と左足のように、一歩ごとに違う水音。この音で敵が気づく
                HZ_WATER => { ev.push(Ev::Sfx(if (self.x + self.y) % 2 == 0 { "splash1" } else { "splash2" })); for f in &mut self.foes { if !f.boss && (f.x - self.x).abs() + (f.y - self.y).abs() < 5 && r.pct(25) { f.awake = true; } } }
                HZ_WARP => { let v: Vec<usize> = (0..256).filter(|i| self.map[*i] == FLOOR && self.at(*i as i32 % N, *i as i32 / N).is_none() && self.foe_at(*i as i32 % N, *i as i32 / N).is_none()).collect(); if !v.is_empty() { let i = *r.pick(&v) as i32; self.x = i % N; self.y = i / N; self.ox = self.x; self.oy = self.y; ev.push(Ev::Sfx("warp")); ev.push(Ev::Warped); } }
                _ => {} } }
            _ => {}
        }
    }
    fn move_foes(&mut self, p: &Player, r: &mut Rng, ev: &mut Vec<Ev>) {
        let st = p.mods().stealth; let (px, py) = (self.x, self.y); let dist = distances(&self.map, px, py);
        for i in 0..self.foes.len() {
            let f = self.foes[i].clone(); if f.boss { continue; }
            let d = (f.x - px).abs() + (f.y - py).abs(); let see = d <= 6 && self.clear_line(f.x, f.y, px, py);
            if !f.awake { if see && d <= 4 && r.pct((18 - st * 3).max(3)) { self.foes[i].awake = true; } continue; }
            let shy = matches!(f.sp, METAL | JEWEL | GOLD); let chase = see && r.pct((85 - st * 12).max(15));
            if r.pct(if f.sp == YELLOW { 10 } else { 28 }) { continue; }
            let opts: Vec<(i32, i32)> = DIRS.iter().map(|(a, b)| (f.x + a, f.y + b)).filter(|(a, b)| !matches!(self.tile(*a, *b), WALL | UP | DOWN) && self.foe_at(*a, *b).is_none() && self.at(*a, *b).is_none()).collect();
            if opts.is_empty() { continue; }
            let key = |o: &(i32, i32)| { let v = dist[ix(o.0, o.1)]; if v < 0 { 99 } else { v } };
            let to = if chase { if shy { *opts.iter().max_by_key(|o| key(o)).unwrap() } else { *opts.iter().min_by_key(|o| key(o)).unwrap() } } else { *r.pick(&opts) };
            if to == (px, py) { if shy { continue; }
                // 背後から触れられると不意打ち
                let (dx, dy) = DIRS[self.dir as usize]; let back = (px - dx, py - dy) == (f.x, f.y); ev.push(Ev::Battle(i, if back { -1 } else { 0 })); return; }
            self.foes[i].x = to.0; self.foes[i].y = to.1;
        }
    }
    /// 宝の段位(装備・鉱石)
    pub fn tier(&self, r: &mut Rng) -> usize { if self.d == 7 { r.range(5, 7) as usize } else { self.d + 1 } }
    fn chest_loot(&mut self, p: &mut Player, r: &mut Rng, big: bool) -> Vec<String> {
        let lv = self.lv(); let m = p.mods(); let mut out = vec![]; let times = if big { 3 } else { 1 };
        for t in 0..times {
            let w = if big { [20, 0, 45, 20, 25] } else { [30, 27, 17, 11, 15 + m.drop / 5] };
            match if big && t == 0 { 2 } else { r.weighted(&w) } {
                0 => { let g = (15 + lv * 9) * r.range(80, 130) / 100 * (100 + m.gold + if self.omen == 1 { 100 } else { 0 }) / 100 * if big { 4 } else { 1 }; p.gold += g; out.push(format!("{}G 手に入れた。", g)); }
                1 => { let v: &[usize] = match lv { 0..=5 => &[POTION, POTION, ANTIDOTE, ETHER, FIREBOTTLE, SMOKE], 6..=18 => &[POTION, HIPOTION, ETHER, FIREBOTTLE, SLEEPDUST, MAPSCROLL, RETURN, SNACK], _ => &[HIPOTION, HIPOTION, HIETHER, ELIXIR, SNACK, SLEEPDUST, MAPSCROLL] }; let i = *r.pick(v); out.push(if give_item(p, i) { format!("{}を手に入れた。", ITEM[i].name) } else { let g = ITEM[i].price / 2; p.gold += g; format!("{}は持ちきれず {}Gにかえた。", ITEM[i].name, g) }); }
                2 => { let t = self.tier(r) - if !big && r.pct(55) { 1 } else { 0 }; let mut g = Gear::new(r.below(7) as u8, t as u8); if big || r.pct(60) { g.affix = r.range(1, AFFIX.len() as i32 - 1) as u8; } if r.pct(30) { g.plus = r.range(1, 2) as u8; } out.push(format!("{}を手に入れた！", g.name())); if p.bag.len() < 40 { p.bag.push(g); } else { let v = g.price() / 3; p.gold += v; out.push(format!("荷物がいっぱいなので {}Gにかえた。", v)); } }
                3 => { let ts: Vec<usize> = DUNGEON[self.d].table.iter().map(|t| t.0).filter(|s| *s < N_CORES).collect(); let k = *r.pick(&ts); let l = core_drop_lv(lv + if big { 15 } else { 0 }, r); p.add_core(k, l); out.push(format!("{}の核Lv{}を手に入れた！", CORE_NAME[k], l)); }
                _ => { let t = self.tier(r); let n = r.range(1, 2); p.ore[t] += n; p.ore_seen[t] = true; out.push(format!("{}の鉱石を{}個手に入れた！", TIER[t], n)); }
            }
        }
        if big && lv >= 12 { p.gem += 1; out.push("宝石を手に入れた！".to_string()); }
        out
    }
}
pub fn core_drop_lv(lv: i32, r: &mut Rng) -> usize { let x = r.below(100); if lv >= 32 && x < 8 { 3 } else if lv >= 18 && x < 25 { 2 } else { 1 } }
pub fn give_item(p: &mut Player, i: usize) -> bool { if p.item_count() < p.bag_size { p.items[i] += 1; true } else { false } }
