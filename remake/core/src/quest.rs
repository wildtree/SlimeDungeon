//! ギルドの依頼と、一日の始まりの処理。
use crate::{bin_struct, data::*, player::*, rng::Rng};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};

pub const Q_HUNT: u8 = 0; pub const Q_ANY: u8 = 1; pub const Q_GOO: u8 = 2; pub const Q_HERB: u8 = 3; pub const Q_ORE: u8 = 4; pub const Q_CORE: u8 = 5;
pub const Q_FLOOR: u8 = 6; pub const Q_BOSS: u8 = 7; pub const Q_LOST: u8 = 8; pub const Q_CHEST: u8 = 9; pub const Q_VARIANT: u8 = 10;
bin_struct!(Quest { kind: u8, a: usize, n: i32, prog: i32, d: usize, limit: i32, gold: i32, gp: i32, reward: (u8, u8), taken: bool, client: u8 });
const CLIENT: [&str; 12] = ["パン屋のおかみ", "心配性の村長", "旅の商人", "町の子どもたち", "薬局の見習い", "貴族の執事", "ひまな学者", "漁師のじいさん", "新婚の夫婦", "劇団の座長", "鍛冶屋の弟子", "匿名希望"];
const REQ_NAMES: [&str; 11] = ["退治の依頼", "腕だめし", "ゼリー集め", "草つみ", "金属の調達", "核の収集", "探索の依頼", "ぬしへの挑戦", "迷子さがし", "宝さがし", "変わり種の調査"];

impl Quest {
    pub fn title(&self) -> &'static str { REQ_NAMES[self.kind as usize] }
    pub fn client(&self) -> &'static str { CLIENT[self.client as usize % CLIENT.len()] }
    pub fn goal(&self) -> String {
        let dn = DUNGEON[self.d].name;
        match self.kind {
            Q_HUNT => format!("{}を{}匹たおす", SPECIES[self.a].name, self.n), Q_ANY => format!("スライムを{}匹たおす", self.n), Q_GOO => format!("スライムゼリーを{}個納める", self.n),
            Q_HERB => format!("{}を{}本納める", HERB[self.a], self.n), Q_ORE => format!("{}の鉱石を{}個納める", TIER[self.a], self.n), Q_CORE => format!("{}の核(Lv1)を{}個納める", CORE_NAME[self.a], self.n),
            Q_FLOOR => format!("{}の地下{}階へ行く", dn, self.a), Q_BOSS => format!("{}のぬしに勝つ", dn), Q_LOST => format!("{}で迷子をさがす", dn), Q_CHEST => format!("宝箱を{}個あける", self.n), _ => format!("変わったスライムを{}匹たおす", self.n),
        }
    }
    pub fn flavor(&self) -> &'static str {
        match self.kind {
            Q_HUNT => ["畑で昼寝をされて困っています。", "観察日記を書いたので、もうじゅうぶんです。", "うちの猫が こわがるんです。"][self.client as usize % 3],
            Q_ANY => "特に理由はないが、減らしておいてほしい。", Q_GOO => ["新作のおやつに使います。", "靴底にぬると 静かに歩けるんですよ。"][self.client as usize % 2], Q_HERB => "棚がからっぽなの。よろしくね。",
            Q_ORE => "いい金属だ。できれば自分で使いたいだろうが。", Q_CORE => "部屋にかざると よく光るのです。", Q_FLOOR => "どんな場所か、見てきて教えてほしい。", Q_BOSS => "あいさつがわりに 一戦どうだね。",
            Q_LOST => "「ちょっと見てくる」と言ったきり戻りません。", Q_CHEST => "中身はさしあげます。数だけ知りたいのです。", _ => "いつもと違う子がいたら、記録してください。",
        }
    }
    /// 迷子のいる階。ぬしの階には置けないので、その手前まで(前の版で最下層になっていた依頼もここで直る)
    pub fn lost_floor(&self) -> i32 { (self.a as i32).min(DUNGEON[self.d].floors - 1) }
    pub fn deliver(&self) -> bool { matches!(self.kind, Q_GOO..=Q_CORE) }
    pub fn have(&self, p: &Player) -> i32 { match self.kind { Q_GOO => p.goo, Q_HERB => p.herb[self.a], Q_ORE => p.ore[self.a], Q_CORE => p.cores[self.a][0] as i32, _ => self.prog } }
    pub fn done(&self, p: &Player) -> bool { self.have(p) >= self.n }
    pub fn reward_text(&self) -> String {
        let r = match self.reward.0 { 1 => ITEM[self.reward.1 as usize].name.to_string(), 2 => format!("{}の鉱石", TIER[self.reward.1 as usize]), 3 => "宝石".to_string(), 4 => format!("{}の核", CORE_NAME[self.reward.1 as usize]), _ => return format!("{}G", self.gold) };
        format!("{}G と {}", self.gold, r)
    }
}
pub fn quest_cap(p: &Player) -> usize { 3 + (p.town[GUILD] >= 3) as usize + (p.town[GUILD] >= 5) as usize }

pub fn make(p: &Player, r: &mut Rng) -> Quest {
    let top = (0..N_DUNGEONS).filter(|d| p.dungeon_open(*d)).max().unwrap_or(0);
    let d = if top > 0 && r.pct(30) { r.below(top as i32) as usize } else { top };
    let dg = &DUNGEON[d]; let di = d as i32;
    let mut kinds = vec![(Q_HUNT, 40), (Q_ANY, 12), (Q_GOO, 12), (Q_HERB, 12), (Q_CORE, 10), (Q_FLOOR, 12), (Q_LOST, 12), (Q_CHEST, 9)];
    if d > 0 { kinds.push((Q_VARIANT, 6)); kinds.push((Q_ORE, 5)); }
    if d < 7 && p.boss[d] > 0 { kinds.push((Q_BOSS, 7)); }
    let w: Vec<i32> = kinds.iter().map(|k| k.1).collect(); let kind = kinds[r.weighted(&w)].0;
    let tw: Vec<i32> = dg.table.iter().map(|t| if t.0 == GOLD || t.0 >= 12 && r.pct(50) { 0 } else { t.1 }).collect();
    let sp = dg.table[r.weighted(&tw)].0; let common = tw[dg.table.iter().position(|t| t.0 == sp).unwrap()] >= 25;
    let fl = dg.floors.min(p.abyss + 6);
    let (a, n, mul) = match kind {
        Q_HUNT => { let n = if common { r.range(4, 8) } else { r.range(2, 4) }; (sp, n, 100) } Q_ANY => (0, r.range(6, 12) + di, 90),
        Q_GOO => (0, r.range(5, 9) + di * 2, 90), Q_HERB => (r.below(3) as usize, r.range(3, 6) + di / 2, 90), Q_ORE => (d.min(6), r.range(1, 2), 190), Q_CORE => (if sp < N_CORES { sp } else { 0 }, if common { 2 } else { 1 }, 140),
        Q_FLOOR => (r.range((fl + 1) / 2, fl).max(2) as usize, 1, 100), Q_BOSS => (0, 1, 170), Q_LOST => (r.range(1, (fl - 1).min(4)) as usize, 1, 130), Q_CHEST => (0, r.range(3, 6), 90), _ => (0, r.range(1, 3), 140),
    };
    let base = 40 + dg.lv * 16 + dg.lv * dg.lv * 3 / 2;
    let gold = base * mul / 100 * (90 + r.below(30)) / 100 * (100 + 5 * (p.town[GUILD] as i32 - 1)) / 100;
    let reward = if r.pct(35 + mul / 10) { match r.below(10) { 0..=4 => (1, *r.pick(&[POTION, ETHER, RETURN, FIREBOTTLE, SNACK, HIPOTION][..if d < 2 { 4 } else { 6 }]) as u8), 5..=6 => (2, (d + 1).min(7) as u8), 7 if d > 2 => (3, 0), _ => (4, if sp < N_CORES { sp } else { 1 } as u8) } } else { (0, 0) };
    Quest { kind, a, n, prog: 0, d, limit: p.day + r.range(5, 9), gold: gold / 5 * 5, gp: (2 + di * 2) * mul.max(100) / 100, reward, taken: false, client: r.below(60) as u8 }
}

/// 一日の始まり。期限切れになった受注中の依頼の数を返す。
pub fn new_day(p: &mut Player, r: &mut Rng) -> usize {
    let day = p.day; let before = p.quests.iter().filter(|q| q.taken).count();
    p.quests.retain(|q| if q.taken { q.limit >= day } else { q.limit > day && !r.pct(30) });
    let lost = before - p.quests.iter().filter(|q| q.taken).count();
    refill(p, r);
    for d in 0..N_DUNGEONS { p.omens[d] = if r.pct(45) { 0 } else { r.range(1, OMEN.len() as i32 - 1) as u8 }; }
    lost
}
pub fn refill(p: &mut Player, r: &mut Rng) {
    let want = 4 + (p.town[GUILD] >= 2) as usize + (p.town[GUILD] >= 4) as usize; let mut guard = 0;
    while p.quests.iter().filter(|q| !q.taken).count() < want && guard < 60 {
        guard += 1; let q = make(p, r);
        if !p.quests.iter().any(|x| x.kind == q.kind && (x.a == q.a || q.kind != Q_HUNT)) || guard > 40 { p.quests.push(q); }
    }
}
/// 達成した依頼を報告する。ギルドが報酬を渡す。
pub fn report(p: &mut Player, i: usize) -> Vec<String> {
    let q = p.quests.remove(i);
    match q.kind { Q_GOO => p.goo -= q.n, Q_HERB => p.herb[q.a] -= q.n, Q_ORE => p.ore[q.a] -= q.n, Q_CORE => p.cores[q.a][0] -= q.n as u8, _ => {} }
    p.gold += q.gold; p.gp += q.gp; p.quest_done += 1;
    match q.reward.0 { 1 => p.items[q.reward.1 as usize] += 1, 2 => { p.ore[q.reward.1 as usize] += 1; p.ore_seen[q.reward.1 as usize] = true } 3 => p.gem += 1, 4 => p.add_core(q.reward.1 as usize, 1), _ => {} }
    vec![format!("「{}」達成！", q.title()), format!("報酬 {}", q.reward_text()), format!("ギルドポイント +{}", q.gp)]
}
/// 次のランクへの条件: (必要ポイント, 必要なぬし)
pub fn rank_req(rank: usize) -> Option<(i32, Option<usize>)> { if rank >= 9 { return None; } let n = rank + 1; Some((RANK_GP[n], if n >= 2 { Some(n - 2) } else { None })) }
pub fn rank_ready(p: &Player) -> bool { rank_req(p.rank).is_some_and(|(g, b)| p.gp >= g && b.is_none_or(|b| p.boss[b] > 0)) }

/// 冒険中のできごとを依頼に反映する
pub fn on_kill(p: &mut Player, sp: usize, var: bool) {
    for q in p.quests.iter_mut().filter(|q| q.taken) { if q.kind == Q_ANY || q.kind == Q_HUNT && q.a == sp || q.kind == Q_VARIANT && var || q.kind == Q_BOSS && sp == BOSS0 + q.d { q.prog = (q.prog + 1).min(q.n); } }
}
pub fn on_floor(p: &mut Player, d: usize, f: i32) { for q in p.quests.iter_mut().filter(|q| q.taken && q.kind == Q_FLOOR && q.d == d) { if f >= q.a as i32 { q.prog = 1; } } }
pub fn on_chest(p: &mut Player) { for q in p.quests.iter_mut().filter(|q| q.taken && q.kind == Q_CHEST) { q.prog = (q.prog + 1).min(q.n); } }
pub fn on_lost(p: &mut Player, d: usize) { if let Some(q) = p.quests.iter_mut().find(|q| q.taken && q.kind == Q_LOST && q.d == d && q.prog == 0) { q.prog = 1; } p.rescued += 1; }
