//! 戦闘。begin() で行動を決め、step() を呼ぶたびに一人ずつ行動する。表示は notes を読む側に任せる。
//! 敵は次の行動を予告する(intent)ので、防御・妨害・攻撃順を考えて戦える。
use crate::{data::*, dungeon::*, player::*, quest, rng::Rng, scenario};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Intent { Atk, Charge, Big, Guard, Magic(u8), Heal, Poison, Sleep, Shock, Flee, Idle, Steal, Fuse(u8), Boom, Summon, Mirror, Drain }
impl Intent {
    pub fn icon(&self) -> &'static str { use Intent::*; match self { Atk | Steal => "i_atk", Big | Boom => "i_big", Charge | Fuse(_) => "i_chg", Guard | Mirror => "i_def", Magic(_) | Drain => "i_mag", Heal | Summon => "i_heal", Poison | Sleep | Shock => "i_stat", Flee => "i_flee", Idle => "i_zzz" } }
    pub fn text(&self) -> &'static str { use Intent::*; match self { Atk => "攻撃", Charge => "ためる", Big => "大技", Guard => "防御", Magic(1) => "火魔法", Magic(2) => "水魔法", Magic(3) => "雷魔法", Magic(4) => "土魔法", Magic(_) => "魔法", Heal => "回復", Poison => "毒", Sleep => "眠り", Shock => "しびれ", Flee => "逃げる", Idle => "ぼんやり", Steal => "盗む", Fuse(3) => "爆発3", Fuse(2) => "爆発2", Fuse(_) => "爆発1", Boom => "爆発！", Summon => "呼ぶ", Mirror => "鏡", Drain => "吸収" } }
}
#[derive(Clone)]
pub struct Enemy { pub sp: usize, pub var: usize, pub tier: usize, pub lv: i32, pub hp: i32, pub maxhp: i32, pub atk: i32, pub def: i32, pub spd: i32, pub mag: i32, pub poison: i32, pub sleep: i32, pub stun: bool, pub guard: bool, pub mirror: bool, pub fuse: u8, pub intent: Intent, pub weak: u8, pub t: i32, pub gone: bool, pub stolen: i32, pub label: String, /** 決闘の大きな相手 */ pub big: bool }
impl Enemy {
    pub fn alive(&self) -> bool { self.hp > 0 && !self.gone }
    pub fn boss(&self) -> bool { self.sp >= BOSS0 || self.big }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx { None, Hit(usize, i32, bool), Miss(usize), EHeal(usize, i32), Die(usize), Gone(usize), PHit(i32), PMiss, PHeal(i32), Cast(u8), Sfx(&'static str), Join }
#[derive(Clone, Debug)]
pub struct Note { pub text: String, pub fx: Fx }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Attack(usize), Tech(usize, usize), Spell(u8, u8, usize), Item(usize, usize), Guard, Flee, Sleep }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome { Going, Win, Lose, Fled }
#[derive(Clone, Copy, PartialEq)]
enum Who { Me, En(usize) }
pub struct Battle {
    pub en: Vec<Enemy>, pub notes: Vec<Note>, pub out: Outcome, queue: Vec<Who>, act: Act, pub boss: bool, pub lv: i32, pub omen: u8, pub floor: i32, pub blessed: bool, pub turn: i32, pub d: usize, /** シナリオの決闘なら依頼の番号 */ pub duel: Option<usize>,
    pub poison: bool, pub asleep: i32, pub shock: bool, pub guard: bool, pub parry: bool, pub clone: bool, pub rubber: i32, pub mist: i32, pub protect: i32, pub reflect: i32, pub focus: i32,
    first: i32, used_guts: bool, boomed: bool, stolen_mat: i32, tally: Vec<(usize, usize, usize, i32)>,
}
pub fn base_hp(l: i32) -> i32 { 10 + l * 5 + l * l * 11 / 100 }
pub fn base_atk(l: i32) -> i32 { 5 + l * 135 / 100 + l * l * 8 / 1000 }
pub fn base_def(l: i32) -> i32 { 2 + l * 11 / 10 }
fn ratio(a: i32, d: i32) -> i32 { if a <= 0 { 0 } else { a * a / (a + d.max(0)) } }

pub fn spawn(sp: usize, var: usize, lv: i32, tier: usize) -> Enemy {
    let s = &SPECIES[sp]; let v = &VARIANT[var]; let f = |b: i32, a: i32, c: i32| (b * a / 100 * c / 100).max(1);
    let hp = f(base_hp(lv), s.hp, v.1);
    let name = if sp == METAL { format!("{}スライム", TIER[tier]) } else { s.name.to_string() };
    Enemy { sp, var, tier, lv, hp, maxhp: hp, atk: f(base_atk(lv), s.atk, v.2), def: f(base_def(lv), s.def, v.3), spd: f(4 + lv * 3 / 10, s.spd, v.4), mag: f(base_atk(lv) * 9 / 10, s.mag, 100), poison: 0, sleep: 0, stun: false, guard: false, mirror: false, fuse: 0, intent: Intent::Atk, weak: s.weak, t: 0, gone: false, stolen: 0, label: format!("{}{}", v.0, name), big: false }
}

impl Battle {
    pub fn new(dv: &Dive, fi: usize, adv: i32, p: &Player, r: &mut Rng) -> Self {
        let f = &dv.foes[fi]; let lv = dv.lv(); let tier = dv.tier(r);
        let mut en = vec![spawn(f.sp, f.var, lv, tier)]; for m in &f.mates { en.push(spawn(*m, 0, lv, tier)); }
        let duel = f.duel.and_then(|i| p.ex.0.run.as_ref()?.s.0.steps.get(i)?.duel.as_ref()); let lv = duel.map_or(lv, |u| u.lv);
        if let Some(u) = duel { let mut e = spawn(u.sp, 0, lv, tier); e.big = true; e.hp = (e.hp * u.hp / 100).max(1); e.maxhp = e.hp; e.atk = e.atk * u.atk / 100; e.mag = e.mag * u.atk / 100; e.def = e.def * u.def / 100; e.label = u.name.clone(); en = vec![e]; for m in &u.mates { en.push(spawn(*m, 0, (lv * 8 / 10).max(1), tier)); } }
        let mut b = Battle { en, notes: vec![], out: Outcome::Going, queue: vec![], act: Act::Guard, boss: f.boss, lv, omen: dv.omen, floor: dv.floor, blessed: dv.blessed, turn: 0, d: dv.d, duel: f.duel, poison: false, asleep: 0, shock: false, guard: false, parry: false, clone: false, rubber: 0, mist: 0, protect: 0, reflect: 0, focus: 0, first: adv, used_guts: dv.guts, boomed: false, stolen_mat: 0, tally: vec![] };
        b.relabel(); for i in 0..b.en.len() { b.plan(i, r); }
        let n = if b.boss { format!("{}が 立ちはだかる！", b.en[0].label) } else if b.en.len() > 1 { format!("{}たちが あらわれた！", b.en[0].label) } else { format!("{}が あらわれた！", b.en[0].label) };
        b.say(n, Fx::Sfx("encounter"));
        if adv > 0 { b.say("相手は こちらに気づいていない！ 先制攻撃のチャンス。", Fx::None); }
        if adv < 0 { b.say("不意をつかれた！", Fx::None); b.queue = (0..b.en.len()).map(Who::En).collect(); b.act = Act::Sleep; }
        if let Some(u) = duel { if !u.word.is_empty() { b.say(format!("「{}」", u.word), Fx::None); } } b
    }
    fn relabel(&mut self) {
        for i in 0..self.en.len() { let l = self.en[i].label.clone(); if l.ends_with(|c: char| ('A'..='H').contains(&c)) { continue; }
            let used: Vec<char> = self.en.iter().filter(|e| e.label.len() == l.len() + 1 && e.label.starts_with(l.as_str())).filter_map(|e| e.label.chars().last()).collect();
            if !used.is_empty() || self.en.iter().filter(|e| e.label == l).count() > 1 { let c = ('A'..='H').find(|c| !used.contains(c)).unwrap_or('H'); self.en[i].label = format!("{}{}", l, c); } }
    }
    fn say(&mut self, s: impl Into<String>, fx: Fx) { self.notes.push(Note { text: s.into(), fx }); }
    pub fn alive(&self) -> Vec<usize> { (0..self.en.len()).filter(|i| self.en[*i].alive()).collect() }
    pub fn busy(&self) -> bool { !self.queue.is_empty() }
    pub fn can_act(&self) -> bool { self.asleep == 0 && !self.shock }

    // ---- 敵の行動予告 ----
    fn plan(&mut self, i: usize, r: &mut Rng) {
        use Intent::*; let n_alive = self.alive().len(); let hurt = self.en.iter().any(|e| e.alive() && e.hp * 10 < e.maxhp * 7);
        let e = &mut self.en[i]; let t = e.t; e.t += 1; let x = r.below(100);
        if e.intent == Charge { e.intent = Big; return; }
        if e.big && e.sp < BOSS0 && t % 4 == 2 { e.intent = Charge; return; }   // 大きな相手は、ときどき力をためる
        e.intent = match e.sp {
            GREEN => if x < 15 { Idle } else { Atk }, BLUE => if x < 35 { Magic(WATER) } else { Atk }, RED => if x < 35 { Magic(FIRE) } else { Atk },
            YELLOW => if x < 25 { Magic(BOLT) } else if x < 42 { Shock } else { Atk }, SOIL => if x < 25 { Guard } else if x < 45 { Charge } else { Atk },
            POISON => if x < 40 { Poison } else { Atk }, PUDDING => if x < 20 { Idle } else { Atk }, RUBBER => if x < 20 { Charge } else { Atk }, SPIKE => if x < 25 { Guard } else { Atk },
            SLEEPY => if x < 32 { Sleep } else if x < 58 { Idle } else { Atk }, MIST => if x < 45 { Magic(WATER) } else { Atk }, ICE => if x < 45 { Magic(WATER) } else if x < 65 { Guard } else { Atk },
            HEALER => if hurt { Heal } else if x < 40 { Idle } else { Atk }, GOLD => if e.stolen > 0 || t > 2 { Flee } else { Steal },
            BOMB => { e.fuse = if e.fuse == 0 { 3 } else { e.fuse - 1 }; if e.fuse == 0 { Boom } else { Fuse(e.fuse) } }
            MIMIC => if x < 40 { Charge } else { Atk }, MAGE => if x < 15 { Sleep } else if x < 85 { Magic(1 + (x % 4) as u8) } else { Idle }, KNIGHT => if x < 45 { Guard } else { Atk },
            MIRROR => if x < 40 { Idle } else { Atk }, SHADOW => if x < 30 { Drain } else if x < 50 { Charge } else { Atk }, JEWEL => if x < 45 { Flee } else { Atk }, METAL => if x < 28 && t > 0 { Flee } else if x < 45 { Idle } else { Atk },
            22 => match t % 4 { 3 => Charge, 1 if e.hp * 2 < e.maxhp && n_alive < 3 && x < 60 => Summon, _ => Atk },
            23 => match t % 5 { 1 => Magic(WATER), 2 => Guard, 3 => Charge, _ => Atk }, 24 => match t % 5 { 0 | 2 => Magic(FIRE), 4 => Charge, _ => Atk },
            25 => match t % 6 { 1 => Magic(BOLT), 3 => Shock, 5 => Charge, _ => Atk }, 26 => match t % 5 { 0 => Poison, 2 if n_alive < 4 => Summon, 3 => if hurt { Heal } else { Magic(EARTH) }, 4 => Charge, _ => Atk },
            27 => match t % 5 { 0 => Mirror, 1 | 3 => Magic(WATER), 4 => Charge, _ => Atk }, 28 => match t % 6 { 0 if n_alive < 3 => Summon, 2 => Magic(1 + (x % 4) as u8), 3 => Guard, 5 => Charge, _ => Atk },
            _ => { let w = 1 + (t % 4) as u8; e.weak = w; match t % 7 { 1 | 4 => Magic(1 + ((t + 1) % 4) as u8), 2 => Drain, 3 => if x < 50 { Mirror } else { Shock }, 6 => Charge, _ => Atk } }
        };
    }

    pub fn begin(&mut self, act: Act, p: &Player, r: &mut Rng) {
        self.act = act; self.turn += 1; self.guard = act == Act::Guard; self.parry = false;
        let d = p.derived(); let w = p.weapon();
        let mut me = d.spd + r.below(6); if w == DAGGER && p.equip[0].is_some() { me += 500; } if w == HAMMER && p.equip[0].is_some() && matches!(act, Act::Attack(_) | Act::Tech(..)) { me -= 500; }
        if self.guard || act == Act::Tech(1, usize::MAX) || w == SWORD && matches!(act, Act::Tech(1, _)) { me += 2000; } if self.first > 0 || self.turn == 1 && p.has(9) && self.first >= 0 { me += 1000; }
        let mut o: Vec<(i32, Who)> = vec![(me, Who::Me)];
        for i in self.alive() { let e = &self.en[i]; let s = e.spd + r.below(6); o.push((s, Who::En(i))); if e.sp == 25 && self.turn % 2 == 0 { o.push((s / 2, Who::En(i))); } }
        if self.first > 0 { o.retain(|x| x.1 == Who::Me); } // 先制: 敵は最初のターン動けない
        o.sort_by_key(|x| -x.0); self.queue = o.into_iter().map(|x| x.1).collect();
        if self.first != 0 { self.first = 0; }
    }
    /// 一人分の行動。ラウンドの最後なら後始末もする。
    pub fn step(&mut self, p: &mut Player, r: &mut Rng) {
        if self.out != Outcome::Going { return; }
        if !self.queue.is_empty() { match self.queue.remove(0) { Who::Me => self.my_turn(p, r), Who::En(i) => if self.en[i].alive() { self.en_turn(i, p, r) } } }
        self.check(p); if self.out == Outcome::Going && self.queue.is_empty() { self.end_round(p, r); self.check(p); }
    }
    fn check(&mut self, p: &mut Player) {
        if self.out != Outcome::Going { return; }
        if p.hp <= 0 { if p.has(6) && !self.used_guts { self.used_guts = true; p.hp = 1; self.say("不屈の心で 踏みとどまった！", Fx::Sfx("quest")); } else { p.hp = 0; self.out = Outcome::Lose; self.queue.clear(); self.say(format!("{}は 目の前が まっくらになった……。", p.name), Fx::Sfx("ko")); return; } }
        if self.alive().is_empty() { self.out = Outcome::Win; self.queue.clear(); }
    }
    pub fn guts_used(&self) -> bool { self.used_guts }
    fn end_round(&mut self, p: &mut Player, r: &mut Rng) {
        let d = p.derived();
        for i in self.alive() { let e = &mut self.en[i]; e.guard = false;
            if e.poison > 0 { e.poison -= 1; let mut dm = (e.maxhp * 8 / 100).max(1); if e.boss() { dm = (dm / 4).max(1); } e.hp = (e.hp - dm).max(0); let l = e.label.clone(); let dead = e.hp == 0; self.say(format!("{}は 毒で{}のダメージ。", l, dm), Fx::Hit(i, dm, false)); if dead { self.kill(i, p, r); } } }
        if self.poison { let dm = (d.maxhp * 5 / 100).max(1); p.hp -= dm; self.say(format!("毒で{}のダメージ。", dm), Fx::PHit(dm)); }
        if d.m.regen > 0 && p.hp > 0 && p.hp < d.maxhp { let n = p.heal((d.maxhp * d.m.regen / 100).max(1)); self.say(format!("体力が{}回復した。", n), Fx::PHeal(n)); }
        for c in [&mut self.rubber, &mut self.mist, &mut self.protect, &mut self.reflect] { if *c > 0 { *c -= 1; } }
        self.guard = false; self.parry = false;
        for i in self.alive() { if self.en[i].sp != 27 || self.en[i].t % 5 != 0 { if self.en[i].t % 2 == 0 { self.en[i].mirror = false; } } self.plan(i, r); }
    }

    // ---- 冒険者 ----
    fn target(&self, t: usize) -> Option<usize> { if self.en.get(t).is_some_and(|e| e.alive()) { Some(t) } else { self.alive().first().copied() } }
    fn my_turn(&mut self, p: &mut Player, r: &mut Rng) {
        if self.asleep > 0 { self.asleep -= 1; self.say(if self.asleep > 0 { "ぐっすり眠っている……。" } else { "眠っていたが 目がさめた。" }, Fx::None); return; }
        if self.shock { self.shock = false; self.say("体がしびれて動けない！", Fx::None); return; }
        match self.act {
            Act::Sleep => {}
            Act::Guard => { let mp = if p.has(4) { 3 } else { 1 }; p.heal_mp(mp); self.say("身を守っている。", Fx::Sfx("guard")); }
            Act::Flee => { if self.boss { self.say("ぬしからは 逃げられない！", Fx::None); return; } let d = p.derived(); let es = self.alive().iter().map(|i| self.en[*i].spd).max().unwrap_or(1); let c = (55 + (d.spd - es) * 4 + self.turn * 10).clamp(25, 100); if r.pct(c) { self.out = Outcome::Fled; self.queue.clear(); self.say("うまく逃げきった！", Fx::Sfx("flee")); } else { self.say("回りこまれてしまった！", Fx::None); } }
            Act::Attack(t) => { let Some(t) = self.target(t) else { return }; let w = p.weapon() as usize; self.train(p, 1); let armed = p.equip[0].is_some(); let n = if armed && w == DAGGER as usize { 2 } else { 1 };
                self.say(format!("{}の攻撃！", p.name), Fx::Sfx("swing")); for _ in 0..n { let st = armed && w == HAMMER as usize && r.pct(22); if let Some(t) = self.target(t) { self.hit(p, r, t, if armed { WPOW[w] } else { 80 }, false, st); } }
                if armed && w == SPEAR as usize { if let Some(b) = self.alive().into_iter().find(|i| *i > t) { self.hit(p, r, b, 50, false, false); } }
                let dm = p.derived().m; if r.pct(dm.double) { if let Some(t) = self.target(t) { self.say("つづけて もう一撃！", Fx::None); self.hit(p, r, t, if armed { WPOW[w] } else { 80 }, false, false); } }
                if armed && w == STAFF as usize { p.heal_mp(2 + p.lv / 12); } p.heal_mp(dm.mp_hit); }
            Act::Tech(k, t) => self.tech(p, r, k, t),
            Act::Spell(k, l, t) => self.spell(p, r, k, l, t),
            Act::Item(i, t) => self.item(p, r, i, t),
        }
    }
    fn train(&mut self, p: &mut Player, n: i32) { if p.equip[0].is_none() { return; } let w = p.weapon() as usize; let a = mastery_lv(p.mastery[w]); p.mastery[w] += n; let b = mastery_lv(p.mastery[w]); if b > a { self.say(format!("{}の熟練度が{}に上がった！", KIND[w], b), Fx::Sfx("level")); for (i, l) in TECH_LV.iter().enumerate() { if *l == b { self.say(format!("技「{}」をひらめいた！", TECH[w][i].name), Fx::None); } } } }
    fn tech(&mut self, p: &mut Player, r: &mut Rng, k: usize, t: usize) {
        let w = p.weapon() as usize; let tc = &TECH[w][k]; if p.mp < tc.mp { self.say("MPが足りない！", Fx::None); return; } p.mp -= tc.mp; self.train(p, 2);
        self.say(format!("{}の「{}」！", p.name, tc.name), Fx::Sfx("tech"));
        if w == SWORD as usize && k == 1 { self.parry = true; return; }
        if w == STAFF as usize && k == 0 { let n = p.heal_mp(8 + p.derived().maxmp / 6); self.say(format!("MPが{}回復した。", n), Fx::PHeal(0)); return; }
        let ts = if tc.all { self.alive() } else { self.target(t).into_iter().collect() };
        for h in 0..tc.hits { for t in ts.iter() {
            let t = if tc.hits > 2 { let a = self.alive(); if a.is_empty() { break; } *r.pick(&a) } else if self.en[*t].alive() { *t } else { continue }; let _ = h; let stun_roll = r.below(100);
            if w == STAFF as usize { let d = p.derived(); let dm = ratio(d.mag, self.en[t].def / 2) * tc.pow / 100; self.magic_hit(p, r, t, dm, NONE); }
            else { self.hit(p, r, t, tc.pow * if w == HAMMER as usize { 110 } else { 100 } / 100, tc.pierce, tc.stun > 0 && stun_roll < tc.stun); if self.en[t].alive() && r.pct(tc.poison) { self.poison_en(t); } }
        } }
    }
    fn poison_en(&mut self, t: usize) { if self.en[t].poison == 0 { let l = self.en[t].label.clone(); self.say(format!("{}は 毒におかされた。", l), Fx::None); } self.en[t].poison = 5; }
    fn power_mul(&self, p: &Player, t: usize) -> i32 { let mut m = 100 + 3 * p.stars(self.en[t].sp); if p.has(14) && p.hp * 10 <= p.derived().maxhp * 3 { m += 50; } if self.blessed { m += 25; } m }
    fn hit(&mut self, p: &mut Player, r: &mut Rng, t0: usize, pow: i32, pierce: bool, stun: bool) {
        let d = p.derived(); let armed = p.equip[0].is_some(); let w = p.weapon();
        // よろいスライムがかばう
        let t = if self.en[t0].sp != KNIGHT { match self.alive().into_iter().find(|i| self.en[*i].sp == KNIGHT && self.en[*i].guard && *i != t0) { Some(k) => { let l = self.en[k].label.clone(); self.say(format!("{}が 仲間をかばった！", l), Fx::None); k } None => t0 } } else { t0 };
        let ty = match if armed { w } else { HAMMER } { SWORD | DAGGER => SLASH, HAMMER => BLUNT, SPEAR => PIERCE, _ => ARCANE };
        let (sp, asleep) = (self.en[t].sp, self.en[t].sleep > 0);
        if !asleep { let ev = if sp == MIST && !d.m.mist { 40 } else { 4 - d.spd.min(20) / 5 }; if r.pct(ev) { let l = self.en[t].label.clone(); self.say(format!("{}は ひらりとかわした。", l), Fx::Miss(t)); return; } }
        let crit = asleep || r.pct(d.crit); let mut def = self.en[t].def * if self.en[t].guard { 2 } else { 1 };
        if pierce { def = if sp == METAL { def / 12 } else { 0 } } else if crit { def = if sp == METAL { def / 10 } else { def / 2 } }
        let mut dm = ratio(d.atk, def) * pow / 100 * if crit { 170 } else { 100 } / 100;
        let ph = SPECIES[sp].phys[ty]; dm = dm * if sp == MIST && d.m.mist { ph.max(110) } else { ph } / 100;
        if d.m.elem > 0 { if self.en[t].weak == d.m.elem { dm = dm * (140 + d.m.elem_pw + d.m.weak) / 100; } else if SPECIES[sp].resist == d.m.elem { dm = dm * 70 / 100; } }
        dm = (dm * self.power_mul(p, t) / 100 * r.range(90, 110) / 100).max(1); p.best_dmg = p.best_dmg.max(dm);
        self.damage(t, dm, crit); 
        if d.m.leech > 0 { p.heal((dm * d.m.leech / 100).max(1)); }
        if d.m.splash > 0 { for o in self.alive() { if o != t { let s = dm * d.m.splash / 100; if s > 0 { self.damage(o, s, false); if self.en[o].hp == 0 { self.kill(o, p, r); } } } } }
        if d.m.steal > 0 && r.pct(d.m.steal) { p.goo += 1; self.stolen_mat += 1; self.say("スライムゼリーをすくい取った。", Fx::None); }
        if sp == SPIKE && armed && w != SPEAR || sp == RUBBER && ty == BLUNT { let n = (dm / if sp == SPIKE { 4 } else { 3 }).clamp(1, p.derived().maxhp / 6); p.hp -= n; self.say(if sp == SPIKE { format!("とげが刺さって{}のダメージ！", n) } else { format!("はね返されて{}のダメージ！", n) }, Fx::PHit(n)); }
        if self.en[t].hp > 0 {
            let bs = self.en[t].boss(); let cut = if bs { 4 } else { 1 };
            if !bs && r.pct(d.m.death) { self.en[t].hp = 0; self.say("影が命を刈りとった！", Fx::None); }
            else {
                if (stun && (!bs || r.pct(35))) || r.pct(d.m.stun / cut) { self.stun(t); }
                if r.pct(d.m.freeze / cut) { let l = self.en[t].label.clone(); self.say(format!("{}は 凍りついた！", l), Fx::None); self.en[t].stun = true; }
                if r.pct(d.m.poison) { self.poison_en(t); } if r.pct(d.m.sleep / cut) { self.sleep_en(t, r); }
                if sp == PUDDING && ty == SLASH && self.en[t].hp >= 8 && self.alive().len() < 4 { let mut c = self.en[t].clone(); c.hp /= 2; self.en[t].hp -= c.hp; c.var = 0; c.big = false; c.label = SPECIES[PUDDING].name.to_string(); c.sleep = 0; self.join(c); self.say("プリンスライムは ふたつに分かれた！", Fx::Join); }
            }
        }
        if self.en[t].hp == 0 { self.kill(t, p, r); }
    }
    fn stun(&mut self, t: usize) { let e = &mut self.en[t]; e.stun = true; if e.intent == Intent::Big { e.intent = Intent::Atk; } let l = e.label.clone(); self.say(format!("{}は ひるんだ！", l), Fx::None); }
    fn sleep_en(&mut self, t: usize, r: &mut Rng) { self.en[t].sleep = r.range(2, 3); let l = self.en[t].label.clone(); self.say(format!("{}は 眠ってしまった。", l), Fx::None); }
    fn join(&mut self, e: Enemy) { if let Some(i) = self.en.iter().position(|x| !x.alive()) { self.en[i] = e; } else if self.en.len() < 4 { self.en.push(e); } self.relabel(); }
    fn damage(&mut self, t: usize, dm: i32, crit: bool) {
        let e = &mut self.en[t]; e.hp = (e.hp - dm).max(0); if e.sleep > 0 { e.sleep = 0; } let l = e.label.clone();
        self.say(if crit { format!("会心の一撃！ {}に{}のダメージ。", l, dm) } else { format!("{}に{}のダメージ。", l, dm) }, Fx::Hit(t, dm, crit));
    }
    fn kill(&mut self, t: usize, p: &mut Player, _r: &mut Rng) {
        if self.en[t].gone { return; } self.en[t].hp = 0; let (sp, var, l, st) = (self.en[t].sp, self.en[t].var, self.en[t].label.clone(), self.en[t].stolen); self.say(format!("{}を やっつけた！", l), Fx::Die(t));
        self.tally.push((sp, var, self.en[t].tier, self.en[t].lv)); p.kills[sp] += 1; if var == 5 { p.shiny += 1; } if self.duel.is_none() || sp < BOSS0 { quest::on_kill(p, sp, var > 0); } scenario::on_kill(p, sp, var > 0, self.d, self.duel.is_some() && self.en[t].big); self.en[t].gone = true;
        if st > 0 { p.gold += st; self.say(format!("盗まれた{}Gを とりもどした。", st), Fx::None); }
        let k = p.mods().mp_kill; if k > 0 { p.heal_mp(k); }
    }
    fn magic_hit(&mut self, p: &mut Player, r: &mut Rng, t: usize, dm: i32, el: u8) {
        let sp = self.en[t].sp; let d = p.derived();
        if (sp == MIRROR && self.en[t].sleep == 0) || self.en[t].mirror { let n = (dm / 3).clamp(1, d.maxhp / 4); p.hp -= n; self.say(format!("鏡が魔法をはね返した！ {}のダメージ。", n), Fx::PHit(n)); return; }
        let mut dm = dm * SPECIES[sp].phys[ARCANE] / 100; if el > 0 { if self.en[t].weak == el { dm = dm * (150 + d.m.weak) / 100; } else if SPECIES[sp].resist == el { dm = dm * 50 / 100; } }
        dm = (dm * self.power_mul(p, t) / 100 * r.range(92, 108) / 100).max(1); self.damage(t, dm, false); if self.en[t].hp == 0 { self.kill(t, p, r); }
    }
    fn spell(&mut self, p: &mut Player, r: &mut Rng, k: u8, l: u8, t: usize) {
        let s = &SPELL[k as usize]; let c = spell_cost(k, l); if p.mp < c { self.say("MPが足りない！", Fx::None); return; } p.mp -= c;
        self.say(format!("{}は {}をとなえた！", p.name, s.name), Fx::Cast(s.elem)); let d = p.derived(); let l = l as i32; let up = 100 + 14 * (l - 1);
        let fc = if s.pow > 0 { let f = self.focus; self.focus = 0; 100 + f } else { 100 };
        match k as usize {
            GREEN => { let n = p.heal((12 + d.mag * 11 / 10) * up / 100); self.say(format!("HPが{}回復した。", n), Fx::PHeal(n)); }
            HEALER => { let n = p.heal((30 + d.mag * 26 / 10) * up / 100); self.poison = false; self.shock = false; self.say(format!("HPが{}回復した。", n), Fx::PHeal(n)); }
            PUDDING => { self.clone = true; self.say("分身があらわれた。", Fx::None); }
            RUBBER => { self.rubber = 4 + l / 2; self.say("体がゴムのようにはずむ。", Fx::None); } MIST => { self.mist = 4 + l / 2; self.say("霧が体をつつむ。", Fx::None); }
            KNIGHT => { self.protect = 6 + l; self.say("守りがかたくなった。", Fx::None); } MIRROR => { self.reflect = 5 + l / 2; self.say("光の鏡があらわれた。", Fx::None); }
            MAGE => { self.focus = 110 + 15 * l; self.say("魔力が高まっていく……。", Fx::None); }
            SLEEPY => for i in self.alive() { let b = self.en[i].boss(); if r.pct(if b { 12 } else { 55 + l * 7 }) { self.sleep_en(i, r); } else { self.say(format!("{}には効かなかった。", self.en[i].label), Fx::None); } },
            GOLD => { let g = (20 + p.lv * 6 * l).min(p.gold); p.gold -= g; self.say(format!("{}Gを投げつけた！", g), Fx::None); for i in self.alive() { let dm = ratio(g * 3 / 4 + d.mag / 2, self.en[i].def / 2); let sp = self.en[i].sp; let dm = (dm * if sp == METAL { 40 } else { 100 } / 100).max(1); self.damage(i, dm, false); if self.en[i].hp == 0 { self.kill(i, p, r); } } }
            _ => { let ts = if s.all { self.alive() } else { self.target(t).into_iter().collect() };
                for i in ts { if !self.en[i].alive() { continue; } let def = self.en[i].def / if k as usize == SPIKE { 4 } else { 2 }; let dm = ratio(d.mag, def) * s.pow / 100 * up / 100 * fc / 100; let h0 = self.en[i].hp; self.magic_hit(p, r, i, dm, s.elem);
                    if k as usize == SHADOW { let n = p.heal((h0 - self.en[i].hp) / 2); if n > 0 { self.say(format!("HPを{}吸いとった。", n), Fx::PHeal(n)); } }
                    if self.en[i].alive() { if k as usize == POISON { self.poison_en(i); } if k as usize == ICE && r.pct(if self.en[i].boss() { 8 } else { 25 + l * 3 }) { self.en[i].stun = true; self.say(format!("{}は 凍りついた！", self.en[i].label), Fx::None); } } } }
        }
    }
    fn item(&mut self, p: &mut Player, r: &mut Rng, i: usize, t: usize) {
        if p.items[i] <= 0 { return; } p.items[i] -= 1; self.say(format!("{}を使った。", ITEM[i].name), Fx::Sfx("pick"));
        match i {
            FIREBOTTLE => for e in self.alive() { let dm = 14 + self.lv * 5; self.magic_hit(p, r, e, dm, FIRE); },
            SMOKE => if self.boss { self.say("ぬしには効かなかった。", Fx::None) } else { self.out = Outcome::Fled; self.queue.clear(); self.say("煙にまぎれて逃げた！", Fx::Sfx("flee")) },
            SLEEPDUST => for e in self.alive() { if r.pct(if self.en[e].boss() { 20 } else { 85 }) { self.sleep_en(e, r); } },
            SNACK => if let Some(e) = self.target(t) { let l = self.en[e].label.clone(); let sp = self.en[e].sp; if self.en[e].boss() { let h = self.en[e].maxhp / 20; self.en[e].hp = (self.en[e].hp + h).min(self.en[e].maxhp); self.say(format!("{}は おいしそうに食べた。", l), Fx::EHeal(e, h)); } else { self.en[e].gone = true; self.say(format!("{}は よろこんで帰っていった。", l), Fx::Gone(e)); if sp < N_CORES { p.add_core(sp, 1); self.say(format!("おれいに{}の核をくれた！", CORE_NAME[sp]), Fx::Sfx("quest")); } else if sp == METAL { let t = self.en[e].tier; p.ore[t] += 2; p.ore_seen[t] = true; self.say(format!("おれいに{}の鉱石をくれた！", TIER[t]), Fx::Sfx("quest")); } else if sp == JEWEL { p.gem += 1; self.say("おれいに宝石をくれた！", Fx::Sfx("quest")); } } },
            _ => { let (h, m) = use_item(p, i); if i == ANTIDOTE || i == ELIXIR { self.poison = false; self.shock = false; } self.say(if h > 0 { format!("HPが{}回復した。", h) } else if m > 0 { format!("MPが{}回復した。", m) } else { "体が軽くなった。".to_string() }, Fx::PHeal(h)); }
        }
    }

    // ---- 敵 ----
    fn en_turn(&mut self, i: usize, p: &mut Player, r: &mut Rng) {
        use Intent::*; let l = self.en[i].label.clone();
        if self.en[i].sleep > 0 { self.en[i].sleep -= 1; self.say(format!("{}は 眠っている。", l), Fx::None); return; }
        if self.en[i].stun { self.en[i].stun = false; self.say(format!("{}は 動けない。", l), Fx::None); return; }
        match self.en[i].intent {
            Atk => { self.say(format!("{}の攻撃！", l), Fx::None); self.hurt(i, p, r, 100, false); }
            Charge => self.say(format!("{}は 力をためている……！", l), Fx::Sfx("charge")),
            Big => { self.say(format!("{}の 渾身の一撃！！", l), Fx::Sfx("big")); self.hurt(i, p, r, 230, false); }
            Guard => { self.en[i].guard = true; self.say(format!("{}は 身を固めている。", l), Fx::Sfx("guard")); }
            Mirror => { self.en[i].mirror = true; self.say(format!("{}は 魔法の鏡をはった！", l), Fx::Sfx("magic")); }
            Magic(e) => { self.say(format!("{}は {}の魔法をとなえた！", l, ELEM[e as usize]), Fx::Cast(e)); self.hurt_magic(i, p, r, 100, e); }
            Drain => { self.say(format!("{}は 体力を吸いとろうとしている！", l), Fx::Cast(0)); let h = p.hp; self.hurt_magic(i, p, r, 90, 0); let n = (h - p.hp).max(0); if n > 0 { let e = &mut self.en[i]; e.hp = (e.hp + n).min(e.maxhp); } }
            Heal => { if let Some(t) = self.alive().into_iter().min_by_key(|t| self.en[*t].hp * 100 / self.en[*t].maxhp) { let n = (self.en[i].mag * 2).min(self.en[t].maxhp / 3).max(4); let e = &mut self.en[t]; e.hp = (e.hp + n).min(e.maxhp); let tl = e.label.clone(); self.say(format!("{}の いやしの光！ {}が{}回復。", l, tl, n), Fx::EHeal(t, n)); } }
            Poison => { self.say(format!("{}は 毒の泡をとばした！", l), Fx::Cast(0)); if !self.dodge(p, r) { if r.pct(75 * (100 - p.mods().res_poison.min(100)) / 100) { self.poison = true; self.say("毒におかされた！", Fx::Sfx("hurt")); } else { self.say("毒を受けつけなかった。", Fx::None); } } if self.en[i].boss() { self.hurt_magic(i, p, r, 60, 0); } }
            Sleep => { self.say(format!("{}は 眠りの歌をうたった♪", l), Fx::Cast(0)); if r.pct(55 * (100 - p.mods().res_ail.min(100)) / 100) { self.asleep = 1 + r.below(2); self.say("眠ってしまった！", Fx::None); } else { self.say("なんとか眠気をこらえた。", Fx::None); } }
            Shock => { self.say(format!("{}は 電気をはなった！", l), Fx::Cast(BOLT)); self.hurt_magic(i, p, r, 50, BOLT); if r.pct(50 * (100 - p.mods().res_ail.min(100)) / 100) { self.shock = true; self.say("体がしびれた！", Fx::None); } }
            Flee => { self.en[i].gone = true; self.say(format!("{}は 逃げだした。", l), Fx::Gone(i)); }
            Idle => self.say(match r.below(3) { 0 => format!("{}は ぷるぷるしている。", l), 1 => format!("{}は ようすを見ている。", l), _ => format!("{}は あくびをした。", l) }, Fx::None),
            Steal => { self.say(format!("{}は お金をねらっている！", l), Fx::None); if self.hurt(i, p, r, 60, false) { let g = (p.gold * 8 / 100).clamp(0, 50 + self.lv * 30); if g > 0 { p.gold -= g; self.en[i].stolen += g; self.say(format!("{}Gを盗まれた！", g), Fx::Sfx("hurt")); } } }
            Fuse(n) => self.say(format!("{}の導火線が ちりちり燃えている……あと{}！", l, n), Fx::Sfx("charge")),
            Boom => { self.say(format!("{}は 大爆発した！！", l), Fx::Sfx("boom")); let d = p.derived(); let q = self.en[i].atk * 5; let mut dm = ratio(q, d.def) * (100 - d.m.boom_res.min(100)) / 100 * (100 - d.m.res[1].min(80)) / 100; if self.guard { dm = dm / if p.has(4) { 4 } else { 2 }; } let dm = dm.min(d.maxhp * 85 / 100).max(1); p.hp -= dm; self.boomed = true; self.say(format!("{}のダメージ！", dm), Fx::PHit(dm)); self.en[i].gone = true; self.en[i].hp = 0; for o in self.alive() { if !self.en[o].boss() { let q = self.en[o].maxhp / 2; self.damage(o, q, false); if self.en[o].hp == 0 { self.kill(o, p, r); } } } self.say("", Fx::Gone(i)); }
            Summon => { let (lv, kinds): (i32, &[usize]) = (self.en[i].lv, match self.en[i].sp { 22 => &[GREEN], 26 => &[POISON, SLEEPY, HEALER], _ => &[KNIGHT, MAGE, HEALER] }); let kd = *r.pick(kinds); let e = spawn(kd, 0, (lv * 8 / 10).max(1), 1); let n = e.label.clone(); self.join(e); let k = self.en.iter().rposition(|x| x.alive() && x.label.starts_with(n.as_str())).unwrap_or(0); self.plan(k, r); self.say(format!("{}は {}を呼んだ！", l, n), Fx::Join); }
        }
    }
    fn dodge(&mut self, p: &Player, r: &mut Rng) -> bool {
        if self.clone { self.clone = false; self.say("分身が身代わりになった！", Fx::PMiss); return true; }
        let e = p.derived().eva + if self.mist > 0 { 35 } else { 0 }; if r.pct(e.min(75)) { self.say("ひらりとかわした！", Fx::PMiss); return true; } false
    }
    fn hurt(&mut self, i: usize, p: &mut Player, r: &mut Rng, pow: i32, _m: bool) -> bool {
        if self.dodge(p, r) { return false; } let d = p.derived(); let def = d.def * if self.protect > 0 { 150 } else { 100 } / 100;
        let mut dm = ratio(self.en[i].atk, def) * pow / 100 * r.range(88, 112) / 100; if self.guard { dm = dm * if p.has(4) { 20 } else { 40 } / 100; } if self.parry { dm = dm * 35 / 100; } if self.rubber > 0 { dm /= 2; }
        dm = (dm * (100 - d.m.phys_res.min(60)) / 100).max(1); p.hp -= dm; if self.asleep > 0 { self.asleep = 0; }
        self.say(format!("{}のダメージを受けた。", dm), Fx::PHit(dm));
        if d.m.thorns > 0 && p.hp > 0 { let n = (dm * d.m.thorns / 100).max(1); self.damage(i, n, false); if self.en[i].hp == 0 { self.kill(i, p, r); } }
        if self.parry && p.hp > 0 && self.en[i].alive() { self.say("すかさず反撃！", Fx::None); self.hit(p, r, i, 120, false, false); } true
    }
    fn hurt_magic(&mut self, i: usize, p: &mut Player, r: &mut Rng, pow: i32, el: u8) {
        let d = p.derived(); if self.reflect > 0 || r.pct(d.m.reflect) { let dm = ratio(self.en[i].mag, self.en[i].def / 2) * pow / 100; self.say("魔法をはね返した！", Fx::PMiss); self.damage(i, dm.max(1), false); if self.en[i].hp == 0 { self.kill(i, p, r); } return; }
        if self.dodge(p, r) { return; } let md = d.def * 6 / 10 + p.wi / 2; let mut dm = ratio(self.en[i].mag, md) * pow / 100 * r.range(90, 110) / 100; if self.guard { dm = dm * if p.has(4) { 25 } else { 50 } / 100; }
        dm = dm * (100 - d.m.res[el as usize].min(90)) / 100 * (100 - d.m.mag_res.min(60)) / 100; let dm = dm.max(1); p.hp -= dm; if self.asleep > 0 { self.asleep = 0; } self.say(format!("{}のダメージを受けた。", dm), Fx::PHit(dm));
    }

    /// 勝利の報酬。表示用の文を返す。
    pub fn spoils(&mut self, p: &mut Player, d: usize, r: &mut Rng) -> Vec<String> {
        let m = p.mods(); let (mut ex, mut g, mut goo) = (0, 0, self.stolen_mat); let mut out = vec![]; let mut got: Vec<String> = vec![];
        for (sp, var, tier, lv) in self.tally.clone() {
            let s = &SPECIES[sp]; let v = &VARIANT[var]; ex += (3 + lv * 3 / 2 + lv * lv * 6 / 100) * s.exp / 100 * v.5 / 100; g += (3 + lv * 2) * s.gold / 100 * r.range(80, 120) / 100;
            if r.pct(55 + m.drop / 2) { let n = 1 + (lv > 15) as i32 + (var == 1) as i32 * 3; goo += n; }
            let cp = (9 + v.6 + (self.omen == 4) as i32 * 12) * (100 + m.core) / 100; if sp < N_CORES && r.pct(cp) { let l = core_drop_lv(lv, r); p.add_core(sp, l); got.push(format!("{}の核Lv{}", CORE_NAME[sp], l)); }
            if sp == METAL { let n = r.range(2, 3); p.ore[tier] += n; p.ore_seen[tier] = true; got.push(format!("{}の鉱石×{}", TIER[tier], n)); } else if matches!(sp, SOIL | KNIGHT) && r.pct(8 + m.drop / 6) { let t = if d == 7 { 5 } else { d + 1 }; p.ore[t] += 1; p.ore_seen[t] = true; got.push(format!("{}の鉱石", TIER[t])); }
            if sp == JEWEL { p.gem += 1; got.push("宝石".to_string()); } if sp == MIMIC { let t = if d == 7 { 6 } else { d + 1 }; let mut x = Gear::new(r.below(7) as u8, t as u8); x.affix = r.range(1, AFFIX.len() as i32 - 1) as u8; x.plus = 1; got.push(x.name()); if p.bag.len() < 40 { p.bag.push(x); } }
            if r.pct(4 + m.drop / 10) { let i = *r.pick(&[POTION, ANTIDOTE, ETHER, FIREBOTTLE]); if give_item(p, i) { got.push(ITEM[i].name.to_string()); } }
        }
        let deep = 100 + 6 * (self.floor - 1).min(20); ex = ex * deep / 100 * (100 + m.exp + if self.omen == 2 { 20 } else { 0 }) / 100; g = g * (100 + m.gold + if self.omen == 1 { 100 } else { 0 }) / 100;
        p.drops += ex; p.gold += g; p.goo += goo; if self.boomed { p.blasts += 1; }
        if !self.tally.is_empty() { out.push(format!("経験のしずく+{}  {}G{}", ex, g, if goo > 0 { format!("  ゼリー×{}", goo) } else { String::new() })); }
        for s in got { out.push(format!("{}を手に入れた！", s)); }
        if m.after > 0 && p.hp > 0 { let n = p.derived().maxhp * m.after / 100; p.heal(n); }
        if let Some(i) = self.duel { scenario::on_reach(p, i); } else if self.boss { if let Some(b) = self.tally.iter().find(|t| t.0 >= BOSS0) { p.boss[b.0 - BOSS0] += 1; } }
        out
    }
}
/// 戻り値 (HP回復, MP回復)
pub fn use_item(p: &mut Player, i: usize) -> (i32, i32) { match i { POTION => { let m = p.derived().maxhp; (p.heal((m / 4).max(40)), 0) } HIPOTION => { let m = p.derived().maxhp; (p.heal((m / 2).max(120)), 0) } ELIXIR => (p.heal(9999), p.heal_mp(999)), ETHER => { let m = p.derived().maxmp; (0, p.heal_mp((m / 4).max(15))) } HIETHER => { let m = p.derived().maxmp; (0, p.heal_mp((m * 6 / 10).max(50))) }, _ => (0, 0) } }
