//! 冒険者。装備・核・特性・称号・料理の効果を Mods に合算し、Derived(実際の強さ)を作る。
use crate::{bin_struct, data::*, quest::Quest, rng::Rng, scenario::{Medal, Tail}};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};

bin_struct!(#[derive(PartialEq)] Gear { kind: u8, tier: u8, plus: u8, affix: u8, cores: Vec<Option<(u8, u8)>> });
impl Gear {
    pub fn new(kind: u8, tier: u8) -> Self { let n = if kind == CHARM { CSOCK } else { WSOCK }[tier as usize]; Gear { kind, tier, plus: 0, affix: 0, cores: vec![None; n] } }
    pub fn name(&self) -> String {
        let mut s = format!("{}{}の{}", AFFIX[self.affix as usize].0, TIER[self.tier as usize], KIND[self.kind as usize]);
        if self.plus > 0 { s += &format!("+{}", self.plus); } s
    }
    pub fn slot(&self) -> usize { match self.kind { ARMOR => 1, CHARM => 2, _ => 0 } }
    /// 主となる数値(攻撃/防御/魔力)
    pub fn power(&self) -> i32 {
        let t = self.tier as usize; let b = match self.kind { ARMOR => ADEF[t], CHARM => CMAG[t], _ => WATK[t] };
        b + (b * 8 * self.plus as i32 + 99) / 100
    }
    pub fn stat_name(&self) -> &'static str { match self.kind { ARMOR => "防御", CHARM => "魔力", _ => "攻撃" } }
    pub fn price(&self) -> i32 { GEAR_PRICE[self.tier as usize] * (100 + 25 * self.plus as i32 + if self.affix > 0 { 40 } else { 0 }) / 100 }
}

/// 核をはめた場所ごとの効果の説明
pub fn core_effect(kind: u8, lv: u8, slot: usize) -> String {
    let l = lv as i32;
    if slot == 2 { let s = &SPELL[kind as usize]; return format!("魔法「{}」(MP{})", s.name, spell_cost(kind, lv)); }
    let w = slot == 0;
    match (kind as usize, w) {
        (GREEN, true) => format!("与ダメージの{}%を吸収", l * 2 + 1), (GREEN, false) => format!("最大HP+{}", 6 * l * l.max(2)),
        (BLUE, true) => format!("水属性の武器(弱点+{}%)", 10 * l), (BLUE, false) => format!("水耐性{}%", 20 + l * 10),
        (RED, true) => format!("火属性の武器(弱点+{}%)", 10 * l), (RED, false) => format!("火耐性{}%", 20 + l * 10),
        (YELLOW, true) => format!("雷属性の武器(弱点+{}%)", 10 * l), (YELLOW, false) => format!("雷耐性{}%", 20 + l * 10),
        (SOIL, true) => format!("土属性の武器(弱点+{}%)", 10 * l), (SOIL, false) => format!("土耐性{}%", 20 + l * 10),
        (POISON, true) => format!("{}%で毒を与える", 15 * l), (POISON, false) => format!("毒を{}%で防ぐ", (40 + 15 * l).min(100)),
        (PUDDING, true) => format!("{}%で追加攻撃", 5 * l), (PUDDING, false) => format!("回復量+{}%", 12 * l),
        (RUBBER, true) => format!("{}%でひるませる", 5 * l), (RUBBER, false) => format!("物理被害-{}%", 4 * l),
        (SPIKE, true) => format!("会心+{}%", 4 * l), (SPIKE, false) => format!("攻撃を{}%返す", 12 * l),
        (SLEEPY, true) => format!("{}%で眠らせる", 5 * l), (SLEEPY, false) => format!("眠り・しびれを{}%防ぐ", (40 + 15 * l).min(100)),
        (MIST, true) => format!("霧も斬れる 威力+{}%", 3 * l), (MIST, false) => format!("回避+{}%", 3 * l),
        (ICE, true) => format!("{}%で凍らせる", 4 * l), (ICE, false) => format!("魔法被害-{}%", 4 * l),
        (HEALER, true) => format!("戦闘後HP{}%回復", 4 * l), (HEALER, false) => format!("毎ターンHP{}%回復", l + 1),
        (GOLD, true) => format!("お金+{}%", 15 * l), (GOLD, false) => format!("宝の落ちる率+{}%", 6 * l),
        (BOMB, true) => format!("攻撃の{}%が他の敵にも", 12 * l), (BOMB, false) => format!("爆発被害-{}%", (40 + 12 * l).min(100)),
        (MIMIC, true) => format!("{}%で素材を盗む", 6 * l), (MIMIC, false) => format!("経験値+{}%", 4 * l),
        (MAGE, true) => format!("攻撃するとMP+{}", l), (MAGE, false) => format!("最大MP+{}", 6 * l),
        (KNIGHT, true) => format!("攻撃+{}%", 4 * l), (KNIGHT, false) => format!("防御+{}%", 5 * l),
        (MIRROR, true) => format!("魔力+{}%", 6 * l), (MIRROR, false) => format!("{}%で魔法を反射", 7 * l),
        (_, true) => format!("ぬし以外を{}%で即死", 2 * l), (_, false) => format!("敵に気づかれにくい({})", l),
    }
}
pub fn spell_cost(kind: u8, lv: u8) -> i32 { let b = SPELL[kind as usize].mp; if b == 0 { 0 } else { b + (lv as i32 - 1) * (1 + b / 4) } }

/// 効果の合計。単位は%かそのままの数。
#[derive(Clone, Default, Debug)]
pub struct Mods {
    pub hp: i32, pub hp_flat: i32, pub mp: i32, pub mp_flat: i32, pub atk: i32, pub def: i32, pub mag: i32, pub spd: i32,
    pub crit: i32, pub eva: i32, pub drop: i32, pub core: i32, pub gold: i32, pub exp: i32, pub sell: i32,
    pub leech: i32, pub regen: i32, pub thorns: i32, pub stun: i32, pub poison: i32, pub sleep: i32, pub freeze: i32, pub double: i32, pub death: i32, pub splash: i32, pub steal: i32,
    pub mp_hit: i32, pub mp_kill: i32, pub after: i32, pub heal: i32, pub weak: i32, pub mist: bool,
    pub elem: u8, pub elem_pw: i32, pub res: [i32; 5], pub phys_res: i32, pub mag_res: i32, pub boom_res: i32, pub reflect: i32,
    pub res_poison: i32, pub res_ail: i32, pub sight: i32, pub stealth: i32,
}
/// 計算済みの強さ
#[derive(Clone, Debug)]
pub struct Derived { pub maxhp: i32, pub maxmp: i32, pub atk: i32, pub def: i32, pub mag: i32, pub spd: i32, pub crit: i32, pub eva: i32, pub m: Mods }

bin_struct!(Player {
    name: String, girl: bool, hard: bool,
    lv: i32, exp: i32, /** まだ身についていない経験(宿で眠ると身につく) */ drops: i32,
    hp: i32, mp: i32, base_hp: i32, base_mp: i32, st: i32, te: i32, sp: i32, wi: i32,
    gold: i32, day: i32, gp: i32, rank: usize,
    mastery: [i32; 5], perks: Vec<u8>, pending_lv: i32,
    equip: [Option<Gear>; 3], bag: Vec<Gear>,
    items: [i32; N_ITEMS], bag_size: i32,
    cores: [[u8; 5]; N_CORES], core_seen: [bool; N_CORES],
    ore: [i32; 8], ore_seen: [bool; 8], goo: i32, gem: i32, herb: [i32; 3],
    kills: [i32; N_SPECIES], shiny: i32,
    boss: [i32; 9], abyss: i32, cleared: bool,
    town: [u8; 5], omens: [u8; N_DUNGEONS], meal: u8, meal_ready: u8,
    quests: Vec<Quest>, quest_done: i32, rescued: i32,
    titles: [bool; N_TITLES], title: u8,
    sleeps: i32, faints: i32, dives: i32, steps: i32, blasts: i32, play: i32, in_dive: bool, seed: u32, best_dmg: i32,
    /** シナリオと勲章。前の版の記録にはないので、必ず最後に置く */ ex: Tail,
});

pub fn exp_need(lv: i32) -> i32 { 14 + lv * 10 + lv * lv * 3 + lv * lv * lv / 4 }
pub fn mastery_lv(p: i32) -> i32 { let mut l = 1; while l < 10 && p >= mastery_need(l) { l += 1; } l }
/// 熟練度lからl+1に上がる累計の攻撃回数
pub fn mastery_need(l: i32) -> i32 { 12 * l * l + 8 * l }
pub const RESEARCH: [i32; 5] = [1, 5, 15, 40, 100];
pub const MAX_LV: i32 = 50;

impl Player {
    pub fn new(name: &str, girl: bool, hard: bool, seed: u32) -> Self {
        let mut r = Rng::new(seed);
        let mut p = Player {
            name: name.to_string(), girl, hard, lv: 1, exp: 0, drops: 0, hp: 0, mp: 0, base_hp: 34 + r.below(5), base_mp: 10 + r.below(3),
            st: 4 + r.below(3), te: 4 + r.below(3), sp: 4 + r.below(3), wi: 4 + r.below(3), gold: 120, day: 1, gp: 0, rank: 0,
            mastery: [0; 5], perks: vec![], pending_lv: 0, equip: [None, Some(Gear::new(ARMOR, 0)), Some(Gear::new(CHARM, 0))], bag: vec![],
            items: [0; N_ITEMS], bag_size: 8, cores: [[0; 5]; N_CORES], core_seen: [false; N_CORES], ore: [0; 8], ore_seen: [false; 8], goo: 0, gem: 0, herb: [0; 3],
            kills: [0; N_SPECIES], shiny: 0, boss: [0; 9], abyss: 0, cleared: false, town: [1; 5], omens: [0; N_DUNGEONS], meal: 0, meal_ready: 0,
            quests: vec![], quest_done: 0, rescued: 0, titles: [false; N_TITLES], title: 0, sleeps: 0, faints: 0, dives: 0, steps: 0, blasts: 0, play: 0, in_dive: false, seed: r.next(), best_dmg: 0, ex: Tail::default(),
        };
        p.titles[0] = true; p.items[POTION] = 3; p.items[RETURN] = 1;
        p.equip[2].as_mut().unwrap().cores[0] = Some((GREEN as u8, 1)); p.core_seen[0] = true;
        let d = p.derived(); p.hp = d.maxhp; p.mp = d.maxmp; p
    }
    /// シナリオの称号を名のっていれば、その勲章
    pub fn worn(&self) -> Option<&Medal> { self.ex.0.medals.get(self.ex.0.wear.wrapping_sub(1)) }
    pub fn title_name(&self) -> &str { match self.worn() { Some(m) => &m.award.name, None => TITLE[self.title as usize].0 } }
    pub fn has(&self, perk: u8) -> bool { self.perks.contains(&perk) }
    pub fn weapon(&self) -> u8 { self.equip[0].as_ref().map_or(SWORD, |g| g.kind) }
    pub fn wlv(&self) -> i32 { mastery_lv(self.mastery[self.weapon() as usize]) }
    pub fn stars(&self, s: usize) -> i32 { RESEARCH.iter().filter(|n| self.kills[s] >= **n).count() as i32 }
    pub fn item_count(&self) -> i32 { self.items.iter().sum() }
    pub fn total_kills(&self) -> i32 { self.kills.iter().sum() }
    pub fn seen_species(&self) -> i32 { self.kills.iter().filter(|k| **k > 0).count() as i32 }
    pub fn spells(&self) -> Vec<(u8, u8)> {
        let mut v: Vec<(u8, u8)> = vec![];
        if let Some(g) = &self.equip[2] { for c in g.cores.iter().flatten() { match v.iter_mut().find(|x| x.0 == c.0) { Some(x) => x.1 = x.1.max(c.1), None => v.push(*c) } } }
        v
    }
    pub fn techs(&self) -> Vec<usize> { if self.equip[0].is_none() { return vec![]; } let l = self.wlv(); (0..3).filter(|i| l >= TECH_LV[*i]).collect() }
    pub fn add_core(&mut self, k: usize, lv: usize) { self.core_seen[k] = true; let c = &mut self.cores[k][lv - 1]; *c = c.saturating_add(1).min(99); }
    pub fn dungeon_open(&self, d: usize) -> bool { self.rank >= DUNGEON[d].rank && (d < 7 || self.boss[6] > 0) }
    pub fn exp_need(&self) -> i32 { exp_need(self.lv) }

    pub fn mods(&self) -> Mods {
        let mut m = Mods::default();
        for (slot, g) in self.equip.iter().enumerate() { if let Some(g) = g {
            match g.affix { 1 => m.crit += 8, 2 => { m.atk += 12; m.spd -= 3 } 3 => m.spd += 4, 4 => m.gold += 30, 5 => m.exp += 15, 6 => m.hp += 12, 7 => m.mag += 12, 8 => m.core += 30, 9 => m.thorns += 15, 10 => m.leech += 5, 11 => m.stealth += 2, 12 => m.def += 12, _ => {} }
            if slot < 2 { for (k, l) in g.cores.iter().flatten() { Self::core_mod(&mut m, *k as usize, *l as i32, slot == 0); } }
        } }
        for p in &self.perks { match p { 0 => m.heal += 50, 1 => m.sight += 2, 2 => m.stealth += 2, 3 => m.double += 15, 5 => m.mp_kill += 2, 7 => m.drop += 25, 8 => m.sell += 30, 10 => m.crit += 10, 11 => m.weak += 25, 13 => m.core += 50, _ => {} } }
        if let Some(t) = self.worn() { t.award.apply(&mut m); } else { match self.title { 0 => m.hp += 3, 1 => m.atk += 3, 2 => m.atk += 8, 3 => m.exp += 5, 4 => m.exp += 15, 5 => m.gold += 10, 6 => m.gold += 30, 7 => m.crit += 8, 8 | 9 => m.atk += 8, 10 => m.spd += 6, 11 => m.mag += 10, 12 => m.drop += 20, 13 => m.def += 8, 14 => m.core += 25, 15 => m.core += 15, 16 => m.res[1] += 25, 17 => m.hp += 10, 18 => m.def += 6,
            19 | 20 => { let v = if self.title == 19 { 5 } else { 8 }; m.hp += v; m.mp += v; m.atk += v; m.def += v; m.mag += v }
            21 => m.sell += 20, 22 => m.gold += 20, 23 => m.sight += 1, 24 => m.mp += 10, 25 => m.hp += 8, _ => {} } }
        match self.meal { 1 => m.hp += 15, 2 => m.atk += 12, 3 => m.mag += 12, 4 => { m.gold += 40; m.drop += 15 } 5 => m.regen += 2, 6 => { m.hp += 12; m.atk += 12; m.mag += 12; m.exp += 15 } _ => {} }
        m
    }
    fn core_mod(m: &mut Mods, k: usize, l: i32, w: bool) {
        match (k, w) {
            (GREEN, true) => m.leech += 2 * l + 1, (GREEN, false) => m.hp_flat += 6 * l * l.max(2),
            (BLUE..=SOIL, true) => { let e = [0, WATER, FIRE, BOLT, EARTH][k]; if m.elem == 0 || m.elem == e { m.elem = e; m.elem_pw += 10 * l } }
            (BLUE..=SOIL, false) => m.res[[0, WATER, FIRE, BOLT, EARTH][k] as usize] += 20 + 10 * l,
            (POISON, true) => m.poison += 15 * l, (POISON, false) => m.res_poison += 40 + 15 * l,
            (PUDDING, true) => m.double += 5 * l, (PUDDING, false) => m.heal += 12 * l,
            (RUBBER, true) => m.stun += 5 * l, (RUBBER, false) => m.phys_res += 4 * l,
            (SPIKE, true) => m.crit += 4 * l, (SPIKE, false) => m.thorns += 12 * l,
            (SLEEPY, true) => m.sleep += 5 * l, (SLEEPY, false) => m.res_ail += 40 + 15 * l,
            (MIST, true) => { m.mist = true; m.atk += 3 * l } (MIST, false) => m.eva += 3 * l,
            (ICE, true) => m.freeze += 4 * l, (ICE, false) => m.mag_res += 4 * l,
            (HEALER, true) => m.after += 4 * l, (HEALER, false) => m.regen += l + 1,
            (GOLD, true) => m.gold += 15 * l, (GOLD, false) => m.drop += 6 * l,
            (BOMB, true) => m.splash += 12 * l, (BOMB, false) => m.boom_res += 40 + 12 * l,
            (MIMIC, true) => m.steal += 6 * l, (MIMIC, false) => m.exp += 4 * l,
            (MAGE, true) => m.mp_hit += l, (MAGE, false) => m.mp_flat += 6 * l,
            (KNIGHT, true) => m.atk += 4 * l, (KNIGHT, false) => m.def += 5 * l,
            (MIRROR, true) => m.mag += 6 * l, (MIRROR, false) => m.reflect += 7 * l,
            (_, true) => m.death += 2 * l, (_, false) => m.stealth += l,
        }
    }
    pub fn derived(&self) -> Derived {
        let m = self.mods(); let p = |g: &Option<Gear>| g.as_ref().map_or(0, |g| g.power()); let w = self.weapon();
        let wp = p(&self.equip[0]).max(2);
        let ml = self.wlv();
        let atk = (wp + self.st) * (100 + m.atk + (ml - 1) * 3) / 100;
        let mut mag = self.wi + p(&self.equip[2]);
        if w == STAFF && self.equip[0].is_some() { mag += wp * 70 / 100; mag = mag * (100 + (ml - 1) * 3) / 100; }
        Derived {
            maxhp: ((self.base_hp + m.hp_flat) * (100 + m.hp) / 100).max(1), maxmp: ((self.base_mp + m.mp_flat) * (100 + m.mp) / 100).max(0),
            atk, def: (p(&self.equip[1]) + self.lv / 3) * (100 + m.def) / 100, mag: mag * (100 + m.mag) / 100, spd: (self.sp + m.spd).max(1),
            crit: 4 + self.te / 2 + m.crit + if w == SWORD { 6 } else { 0 }, eva: (2 + self.te / 5 + m.eva).min(50), m,
        }
    }
    pub fn clamp(&mut self) { let d = self.derived(); self.hp = self.hp.min(d.maxhp); self.mp = self.mp.min(d.maxmp); }
    /// 戻り値: 実際に回復した量
    pub fn heal(&mut self, n: i32) -> i32 { let d = self.derived(); let n = n * (100 + d.m.heal) / 100; let o = self.hp; self.hp = (self.hp + n).min(d.maxhp); self.hp - o }
    pub fn heal_mp(&mut self, n: i32) -> i32 { let d = self.derived(); let o = self.mp; self.mp = (self.mp + n).min(d.maxmp); self.mp - o }

    /// レベルアップの選択肢(カード番号0..5、特性は100+番号)
    pub fn level_choices(&self, r: &mut Rng) -> Vec<u8> {
        let next = self.lv + 1 ; let mut v = vec![];
        if next % 5 == 0 { let rest: Vec<u8> = (0..N_PERKS as u8).filter(|p| !self.has(*p)).collect(); let mut rest = rest; while v.len() < 3 && !rest.is_empty() { let i = r.below(rest.len() as i32) as usize; v.push(100 + rest.remove(i)); } }
        else { let mut c: Vec<u8> = (0..6).collect(); while v.len() < 3 { let i = r.below(c.len() as i32) as usize; v.push(c.remove(i)); } }
        v
    }
    pub fn level_up(&mut self, choice: u8) {
        self.lv += 1; self.base_hp += 4 + self.lv / 6; self.base_mp += 1; self.pending_lv = (self.pending_lv - 1).max(0);
        match choice { 0 => self.st += 2, 1 => self.te += 2, 2 => self.sp += 2, 3 => self.wi += 2, 4 => self.base_hp += 10, 5 => self.base_mp += 5, n => self.perks.push(n - 100) }
        let d = self.derived(); self.hp = d.maxhp; self.mp = d.maxmp;
    }
    /// 眠って経験を身につける。上がるレベル数が pending_lv に入る。
    pub fn absorb(&mut self) {
        self.exp += self.drops; self.drops = 0;
        let mut l = self.lv + self.pending_lv;
        while l < MAX_LV && self.exp >= exp_need(l) { self.exp -= exp_need(l); self.pending_lv += 1; l += 1; }
        if l >= MAX_LV { self.exp = 0; }
    }
    /// 新しく得た称号の番号を返す
    pub fn check_titles(&mut self) -> Vec<usize> {
        let ml = |i: usize| mastery_lv(self.mastery[i]) >= 10;
        let c = [true, self.total_kills() >= 100, self.total_kills() >= 1000, self.seen_species() >= 10, self.seen_species() >= N_SPECIES as i32, self.quest_done >= 10, self.quest_done >= 60,
            ml(0), ml(1), ml(2), ml(3), ml(4), self.ore_seen[1..].iter().all(|x| *x), self.equip.iter().flatten().chain(self.bag.iter()).any(|g| g.tier == 7), self.core_seen.iter().all(|x| *x), self.shiny > 0, self.blasts > 0,
            self.boss[6] > 0, self.abyss >= 10, self.abyss >= 50, self.boss[7] > 0, self.town.iter().all(|x| *x >= 5), self.gold >= 100_000, self.rescued >= 5, self.sleeps >= 50, self.faints >= 8];
        let mut v = vec![]; for (i, ok) in c.iter().enumerate() { if *ok && !self.titles[i] { self.titles[i] = true; v.push(i); } } v
    }
}
