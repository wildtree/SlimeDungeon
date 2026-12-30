//! シナリオ: ゴールと、そこへ至る依頼のまとまり。一つが一つのファイル(.slsc)になっている。
//! ファイルは人からもらうこともあるので、読んだら必ず check() を通し、通ったものだけを使う。
use crate::{bin_struct, data::*, dungeon::is_boss_floor, gfx, player::*, save::{sum, Bin, Rd}};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};

/// 挑めるのはC級から
pub const MIN_RANK: usize = 5;
/// 難易度ごとに要るギルドのLv。ギルドを支援するほど、難しいシナリオが回ってくる
pub fn guild_lv(stars: u8) -> u8 { [2, 2, 2, 3, 4, 5][(stars as usize).min(5)] }
pub const EXT: &str = "slsc";
pub const MAX_FILE: usize = 60_000;

// ---- 条件 ----
pub const C_RANK: u8 = 0; pub const C_LV: u8 = 1; pub const C_BOSS: u8 = 2; pub const C_QUESTS: u8 = 3; pub const C_KILLS: u8 = 4; pub const C_ABYSS: u8 = 5; pub const C_TOWN: u8 = 6;
pub const C_CLEARED: u8 = 7; pub const C_CLEARS: u8 = 8; pub const C_DAY: u8 = 9; pub const C_STEP: u8 = 10; pub const C_CHOICE: u8 = 11; pub const C_ENDING: u8 = 12;
bin_struct!(Cond { kind: u8, a: i32, b: i32, /** シナリオの印と名前(C_CLEARED)。C_ENDING の t は「結末の名前/シナリオの名前」 */ s: String, t: String });
impl Cond {
    /// C_ENDING の (結末の名前, シナリオの名前)
    pub fn ending(&self) -> (&str, &str) { self.t.split_once('/').unwrap_or((&self.t, "")) }
    /// これまでにクリアしたもので決まる条件。シナリオに挑んでいる間は変わらない
    fn past(&self) -> bool { matches!(self.kind, C_CLEARED | C_CLEARS | C_ENDING) }
    fn same(&self, o: &Cond) -> bool { self.kind == o.kind && self.a == o.a && self.s == o.s && (self.kind != C_ENDING || self.ending().0 == o.ending().0) }
    /// self が成り立てば o もかならず成り立つか
    fn implies(&self, o: &Cond) -> bool { match (self.kind, o.kind) { (C_ENDING, C_CLEARED) => self.s == o.s, (C_ENDING | C_CLEARED, C_CLEARS) => o.a <= 1, (C_CLEARS, C_CLEARS) => o.a <= self.a, _ => false } }
}
bin_struct!(/** of のうち n 個以上が成り立つこと */ Need { n: u8, of: Vec<Cond> });

// ---- すること ----
pub const T_HUNT: u8 = 0; pub const T_ANY: u8 = 1; pub const T_VARIANT: u8 = 2; pub const T_CHEST: u8 = 3; pub const T_FLOOR: u8 = 4; pub const T_BOSS: u8 = 5; pub const T_FIND: u8 = 6; pub const T_DUEL: u8 = 7; pub const T_TALK: u8 = 8;
pub const T_CHOICE: u8 = 9; pub const T_GOLD: u8 = 10; pub const T_GOO: u8 = 11; pub const T_GEM: u8 = 12; pub const T_HERB: u8 = 13; pub const T_ORE: u8 = 14; pub const T_CORE: u8 = 15; pub const T_ITEM: u8 = 16; pub const T_GEAR: u8 = 17;
pub const ANYWHERE: u8 = 255;
bin_struct!(Task { kind: u8, a: i32, b: i32, n: i32, d: u8, f: i32 });
/// ダンジョンに置くものの見た目
pub const LOOK: [(&str, &str); 6] = [("人", "lost"), ("石碑", "stone"), ("箱", "bigchest"), ("草", "herb"), ("泉", "fountain"), ("焚き火", "camp")];
bin_struct!(/** 名前つきの相手。hp・atk・def は同じLvのスライムに対する% */ Duel { name: String, sp: usize, lv: i32, hp: i32, atk: i32, def: i32, mates: Vec<usize>, word: String });

// ---- ほうび ----
pub const R_GOLD: u8 = 0; pub const R_GP: u8 = 1; pub const R_ITEM: u8 = 2; pub const R_ORE: u8 = 3; pub const R_GEM: u8 = 4; pub const R_CORE: u8 = 5; pub const R_GEAR: u8 = 6;
bin_struct!(Reward { kind: u8, a: u8, b: u8, c: u8, n: i32 });
/// シナリオの称号の働き: 名前, 上限, 単位
pub const AWARD: [(&str, i32, &str); 14] = [("最大HP", 12, "%"), ("最大MP", 12, "%"), ("攻撃", 10, "%"), ("防御", 10, "%"), ("魔力", 10, "%"), ("速さ", 6, ""), ("会心", 8, "%"), ("お金", 30, "%"), ("経験値", 15, "%"), ("宝の落ちる率", 25, "%"), ("核の落ちる率", 25, "%"), ("売値", 20, "%"), ("視界", 1, ""), ("毎ターンHP回復", 1, "%")];
bin_struct!(Award { name: String, kind: u8, v: i32 });
impl Award { pub fn text(&self) -> String { let a = &AWARD[self.kind as usize % AWARD.len()]; format!("{}+{}{}", a.0, self.v, a.2) }
    pub fn apply(&self, m: &mut Mods) { let v = self.v; match self.kind { 0 => m.hp += v, 1 => m.mp += v, 2 => m.atk += v, 3 => m.def += v, 4 => m.mag += v, 5 => m.spd += v, 6 => m.crit += v, 7 => m.gold += v, 8 => m.exp += v, 9 => m.drop += v, 10 => m.core += v, 11 => m.sell += v, 12 => m.sight += v, _ => m.regen += v } } }

/// 勲章の図柄。art があれば(24x24、1画素4ビット、0は透明)それを、なければ emblem の絵を中央に置く
pub const SHAPE: [&str; 8] = ["丸", "盾", "星", "花", "六角", "菱", "歯車", "しずく"];
bin_struct!(Badge { shape: u8, c1: u8, c2: u8, emblem: String, art: Vec<u8> });

bin_struct!(Step {
    name: String, client: String, goal: bool, /** ゴールには要らないが、勲章の格が上がる */ extra: bool,
    text: String, /** 目的の書きかえ。なぞかけにしたいとき */ say: String, /** 出てくる前に見せる手がかり。空なら存在も見せない */ hint: String, /** 宿屋で聞けるうわさ */ rumor: String,
    needs: Vec<Need>, task: Task, duel: Option<Duel>, opts: Vec<(String, String)>, done: Vec<String>, reward: Vec<Reward>,
});
bin_struct!(Ending { name: String, needs: Vec<Need>, text: Vec<String> });
bin_struct!(Scenario {
    id: String, ver: u16, title: String, author: String, stars: u8, rec: usize, /** 目安の日数 */ par: i32,
    intro: Vec<String>, needs: Vec<Need>, steps: Vec<Step>, ends: Vec<Ending>, badge: Badge, award: Award,
});

// ---- 進み具合(記録に入る) ----
#[derive(Clone, Debug)] pub struct Sealed(pub Scenario);
impl Bin for Sealed { fn w(&self, o: &mut Vec<u8>) { pack(&self.0).w(o) } fn r(i: &mut Rd) -> Option<Self> { unpack(&Vec::<u8>::r(i)?).ok().map(Sealed) } }
bin_struct!(Run { /** ファイルが消えても続けられるよう、中身ごと持つ */ s: Sealed, day: i32, open: Vec<bool>, done: Vec<bool>, prog: Vec<i32>, choice: Vec<u8> });
bin_struct!(Medal { id: String, title: String, stars: u8, badge: Badge, award: Award, /** 1:銅 2:銀 3:金 */ grade: u8, day: i32, best: i32, times: i32, /** 見た結末 */ ends: Vec<(String, Vec<String>)>, all_ends: usize });
bin_struct!(Extra { run: Option<Run>, medals: Vec<Medal>, /** 名のっている称号。0:ふつうの称号 n:medals[n-1] */ wear: usize, /** まだ見せていない知らせ */ news: Vec<String>, /** 貼り出しを知らせたシナリオ */ told: Vec<String> });
impl Default for Extra { fn default() -> Self { Extra { run: None, medals: vec![], wear: 0, news: vec![], told: vec![] } } }
/// 記録の最後に足したもの。前の版の記録にはないので、なければ空から始める
#[derive(Clone, Debug, Default)] pub struct Tail(pub Extra);
impl Bin for Tail { fn w(&self, o: &mut Vec<u8>) { self.0.w(o) } fn r(i: &mut Rd) -> Option<Self> { if i.0.is_empty() { Some(Tail::default()) } else { Extra::r(i).map(Tail) } } }
pub const GRADE: [&str; 4] = ["", "銅", "銀", "金"];

// ---- ファイルの包み ----
// かき混ぜてあるのは、うっかり筋書きが目に入らないようにするため。解読を防ぐ力はない。
const MAGIC: &[u8; 4] = b"SLSC"; const FORMAT: u8 = 1;
fn mix(b: &mut [u8], seed: u32, back: bool) {
    let mut s = seed ^ 0x5b1e_d00d | 1; let mut prev = seed as u8;
    for x in b { s ^= s << 13; s ^= s >> 17; s ^= s << 5; let (k, r) = ((s >> 11) as u8, s >> 24 & 7); let (i, o);
        if back { i = *x; o = i.rotate_right(r) ^ k ^ prev; prev = i; } else { i = *x; o = (i ^ k ^ prev).rotate_left(r); prev = o; } *x = o; }
}
pub fn pack(s: &Scenario) -> Vec<u8> {
    let mut b = vec![]; s.w(&mut b); let c = sum(&b); let mut d = vec![]; c.w(&mut d); d.extend(b); let seed = c.rotate_left(9) ^ 0x1357_2468; mix(&mut d, seed, false);
    let mut o = MAGIC.to_vec(); o.push(FORMAT); seed.w(&mut o); o.extend(d); o
}
/// ファイルを読む。中身がおかしければ理由を返す
pub fn unpack(f: &[u8]) -> Result<Scenario, String> {
    let e = |s: &str| Err(s.to_string()); if f.len() > MAX_FILE { return e("ファイルが大きすぎます。"); }
    let mut r = Rd(f); if r.take(4) != Some(MAGIC) { return e("シナリオのファイルではありません。"); }
    match u8::r(&mut r) { Some(FORMAT) => {} Some(_) => return e("この版のゲームでは読めないシナリオです。"), None => return e("ファイルがこわれています。") }
    let broken = || "ファイルがこわれています。".to_string(); let seed = u32::r(&mut r).ok_or_else(broken)?; let mut d = r.0.to_vec(); mix(&mut d, seed, true);
    let mut r = Rd(&d); let c = u32::r(&mut r).ok_or_else(broken)?; if sum(r.0) != c { return Err(broken()); } let s = Scenario::r(&mut r).ok_or_else(broken)?; if !r.0.is_empty() { return Err(broken()); }
    check(&s).map_err(|e| format!("シナリオの中身に間違いがあります。\n{}", e))?; Ok(s)
}

// ---- 検査 ----
fn ok(b: bool, s: impl Into<String>) -> Result<(), String> { if b { Ok(()) } else { Err(s.into()) } }
fn text(s: &str, w: i32, what: &str) -> Result<(), String> { ok(!s.chars().any(|c| (c as u32) < 32), format!("{}に使えない文字があります", what))?; ok(gfx::tw(s) <= w * 8, format!("{}「{}」が長すぎます(半角{}文字まで)", what, s, w)) }
fn long(s: &str, lines: usize, what: &str) -> Result<(), String> { ok(!s.chars().any(|c| (c as u32) < 32 && c != '\n'), format!("{}に使えない文字があります", what))?; ok(s.len() < 3000 && gfx::wrap(s, 40).len() <= lines, format!("{}が長すぎます({}行まで)", what, lines)) }
fn pages(v: &[String], what: &str) -> Result<(), String> { ok(v.len() <= 12, format!("{}が12枚をこえています", what))?; for s in v { ok(!s.is_empty(), format!("{}に空の枚があります", what))?; long(s, 8, what)?; } Ok(()) }
fn within(v: i32, a: i32, b: i32, what: &str) -> Result<(), String> { ok((a..=b).contains(&v), format!("{}は{}〜{}にしてください", what, a, b)) }
fn conds(v: &[Need], steps: &[Step], own: bool, what: &str) -> Result<(), String> {
    ok(v.len() <= 12, format!("{}の条件が多すぎます", what))?;
    for n in v { ok(n.n >= 1 && n.n as usize <= n.of.len() && n.of.len() <= 24, format!("{}の条件の数が合いません", what))?;
        for c in &n.of { match c.kind {
            C_RANK => within(c.a, 0, 9, "級")?, C_LV => within(c.a, 1, MAX_LV, "Lv")?, C_BOSS => within(c.a, 0, 7, "ぬし")?, C_QUESTS | C_DAY => within(c.a, 1, 9999, "数")?, C_ABYSS => within(c.a, 1, 99, "階")?, C_CLEARS => within(c.a, 1, 99, "数")?,
            C_KILLS => { within(c.a, 0, N_SPECIES as i32 - 1, "種類")?; within(c.b, 1, 9999, "数")?; } C_TOWN => { within(c.a, 0, 4, "店")?; within(c.b, 1, 5, "店のLv")?; }
            C_CLEARED => { good_id(&c.s)?; text(&c.t, 32, "シナリオの名前")?; }
            C_ENDING => { good_id(&c.s)?; let (e, t) = c.ending(); ok(!e.is_empty() && !t.is_empty(), "結末の条件に、結末とシナリオの名前がそろっていません")?; text(e, 24, "結末の名前")?; text(t, 32, "シナリオの名前")?; }
            C_STEP | C_CHOICE => { ok(own, format!("{}では、依頼の条件は使えません", what))?; let q = steps.get(c.a as usize).ok_or("条件にない依頼があります")?; ok(c.kind == C_STEP || c.b >= 0 && (c.b as usize) < q.opts.len(), "条件にない選択肢があります")?; }
            _ => return Err("知らない条件です".to_string()) } } } Ok(())
}
pub fn good_id(s: &str) -> Result<(), String> { ok(!s.is_empty() && s.len() <= 32 && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') && !["con", "prn", "aux", "nul"].contains(&s) && !(s.len() == 4 && (s.starts_with("com") || s.starts_with("lpt"))), "印(id)は半角の英小文字・数字・_ で32文字までにしてください") }
/// 発動条件から分かる、挑む人の最低の級
fn floor_rank(s: &Scenario) -> usize { s.needs.iter().filter(|n| n.n as usize == n.of.len()).flat_map(|n| &n.of).filter(|c| c.kind == C_RANK).map(|c| c.a as usize).max().unwrap_or(0).max(MIN_RANK) }
/// どの依頼も実行でき、どう選んでもゴールへ行けることまで確かめる
pub fn check(s: &Scenario) -> Result<(), String> {
    good_id(&s.id)?; ok(!s.title.is_empty(), "題名がありません")?; text(&s.title, 28, "題名")?; text(&s.author, 24, "作者")?; within(s.stars as i32, 1, 5, "難易度")?; within(s.rec as i32, MIN_RANK as i32, 9, "推奨ランク")?; within(s.par, 1, 999, "目安の日数")?;
    pages(&s.intro, "前書き")?; ok(!s.intro.is_empty(), "前書きがありません")?; conds(&s.needs, &s.steps, false, "発動条件")?;
    ok((2..=24).contains(&s.steps.len()), "依頼は、ゴールを入れて2〜24個にしてください")?; ok(s.steps.iter().filter(|q| q.goal).count() == 1, "ゴールは一つだけにしてください")?;
    let low = floor_rank(s); let king = s.needs.iter().any(|n| n.n as usize == n.of.len() && n.of.iter().any(|c| c.kind == C_BOSS && c.a == 6));
    for (i, q) in s.steps.iter().enumerate() {
        let w = format!("依頼「{}」", q.name); ok(!q.name.is_empty(), "名前のない依頼があります")?; text(&q.name, 24, &w)?; text(&q.client, 24, "依頼主")?; long(&q.text, 6, &w)?; long(&q.say, 2, &w)?; long(&q.hint, 4, &w)?; long(&q.rumor, 4, &w)?; pages(&q.done, &w)?; conds(&q.needs, &s.steps, true, &w)?;
        ok(!q.needs.iter().flat_map(|n| &n.of).any(|c| matches!(c.kind, C_STEP | C_CHOICE) && c.a as usize == i), format!("{}が自分を条件にしています", w))?; ok(!(q.goal && q.extra), "ゴールはおまけにできません")?;
        let t = &q.task; ok((t.kind == T_DUEL) == q.duel.is_some() && (t.kind == T_CHOICE) == !q.opts.is_empty(), format!("{}の中身がそろっていません", w))?;
        match t.kind { T_HUNT => within(t.a, 0, N_SPECIES as i32 - 1, "種類")?, T_ANY | T_VARIANT | T_CHEST | T_FLOOR | T_BOSS | T_DUEL | T_CHOICE | T_GOLD | T_GOO | T_GEM => {} T_FIND => within(t.a, 0, LOOK.len() as i32 - 1, "見た目")?, T_TALK => within(t.a, 0, 4, "店")?, T_HERB => within(t.a, 0, 2, "草")?, T_ORE => within(t.a, 1, 7, "鉱石")?,
            T_CORE => { within(t.a, 0, N_CORES as i32 - 1, "核")?; within(t.b, 1, 5, "核のLv")?; } T_ITEM => within(t.a, 0, N_ITEMS as i32 - 1, "道具")?, T_GEAR => { within(t.a, 0, 6, "装備")?; within(t.b, 0, 7, "素材")?; } _ => return Err("知らない依頼の種類です".to_string()) }
        within(t.n, 1, match t.kind { T_GOLD => 200_000, T_HUNT | T_ANY => 200, T_VARIANT | T_CHEST | T_GOO | T_HERB => 99, T_GEM | T_ORE | T_CORE | T_ITEM => 20, _ => 1 }, "数")?;
        let placed = matches!(t.kind, T_FLOOR | T_BOSS | T_FIND | T_DUEL); ok(t.d == ANYWHERE && !placed || (t.d as usize) < N_DUNGEONS, format!("{}の場所がありません", w))?;
        if t.d != ANYWHERE { let d = t.d as usize; ok(DUNGEON[d].rank <= low && (d < 7 || king), format!("{}の「{}」に、挑む人が入れないことがあります。発動条件を足してください", w, DUNGEON[d].name))?;
            if matches!(t.kind, T_FLOOR | T_FIND | T_DUEL) { within(t.f, 1, DUNGEON[d].floors.min(60), "階")?; ok(t.kind == T_FLOOR || !is_boss_floor(d, t.f), format!("{}: ぬしの階には置けません", w))?; }
            if t.kind == T_HUNT { ok(DUNGEON[d].table.iter().any(|x| x.0 == t.a as usize) || matches!(t.a as usize, METAL | JEWEL), format!("{}: その場所には出ないスライムです", w))?; } }
        if let Some(u) = &q.duel { text(&u.name, 20, "相手の名前")?; ok(!u.name.is_empty(), "相手の名前がありません")?; text(&u.word, 44, "相手のせりふ")?; within(u.sp as i32, 0, N_SPECIES as i32 - 1, "種類")?; ok(!matches!(u.sp, GOLD | BOMB | JEWEL | METAL), "逃げたり爆発したりするスライムは決闘に使えません")?; within(u.lv, 1, 99, "Lv")?; within(u.hp, 50, 3000, "体力")?; within(u.atk, 30, 300, "攻撃")?; within(u.def, 30, 300, "守り")?; ok(u.mates.len() <= 3 && u.mates.iter().all(|m| *m < BOSS0), "手下は3匹まで、ぬし以外です")?; }
        if t.kind == T_CHOICE { ok((2..=4).contains(&q.opts.len()), "選択肢は2〜4個にしてください")?; for (a, b) in &q.opts { ok(!a.is_empty(), "空の選択肢があります")?; text(a, 40, "選択肢")?; long(b, 8, "選択の結果")?; } }
        ok(q.reward.len() <= 6, "ほうびは6つまでです")?; for r in &q.reward { let (a, b) = (r.a as i32, r.b as i32); match r.kind { R_GOLD => within(r.n, 1, 50_000, "お金")?, R_GP => within(r.n, 1, 60, "ポイント")?, R_ITEM => { within(a, 0, N_ITEMS as i32 - 1, "道具")?; within(r.n, 1, 5, "数")?; } R_ORE => { within(a, 1, 7, "鉱石")?; within(r.n, 1, 10, "数")?; } R_GEM => within(r.n, 1, 5, "宝石")?, R_CORE => { within(a, 0, N_CORES as i32 - 1, "核")?; within(b, 1, 4, "核のLv")?; within(r.n, 1, 3, "数")?; } R_GEAR => { within(a, 0, 6, "装備")?; within(b, 0, 7, "素材")?; within(r.c as i32, 0, AFFIX.len() as i32 - 1, "銘")?; within(r.n, 0, 5, "強さ")?; } _ => return Err("知らないほうびです".to_string()) } }
    }
    let goal = s.goal(); ok(s.steps[goal].needs.iter().any(|n| n.of.iter().any(|c| matches!(c.kind, C_STEP | C_CHOICE))), "ゴールの条件に、先にすませる依頼を一つは入れてください")?;
    ok((1..=8).contains(&s.ends.len()), "結末は1〜8個にしてください")?; for e in &s.ends { ok(!e.name.is_empty(), "結末に名前がありません")?; text(&e.name, 24, "結末の名前")?; ok(!e.text.is_empty(), "結末の文がありません")?; pages(&e.text, "結末")?; conds(&e.needs, &s.steps, true, "結末")?; }
    ok(s.ends.last().unwrap().needs.is_empty(), "最後の結末には条件を付けないでください(どれにも当てはまらないときに使います)")?;
    let b = &s.badge; ok((b.shape as usize) < SHAPE.len() && b.c1 < 16 && b.c2 < 16 && (b.art.is_empty() || b.art.len() == 288), "勲章の形か色が正しくありません")?; ok(gfx::img(&b.emblem).is_some_and(|i| !i.pic && i.w <= 24 && i.h <= 24), "勲章の絵がありません")?;
    let a = &s.award; ok(!a.name.is_empty(), "称号がありません")?; text(&a.name, 20, "称号")?; ok((a.kind as usize) < AWARD.len(), "称号の働きが正しくありません")?; within(a.v, 1, AWARD[a.kind as usize].1, AWARD[a.kind as usize].0)?;
    // 選択肢と、これまでにクリアしたものの、すべての組み合わせで、ゴールまで行けるか
    let mut past: Vec<&Cond> = vec![]; for c in s.steps.iter().flat_map(|q| &q.needs).flat_map(|n| &n.of).filter(|c| c.past()) { if !past.iter().any(|x| x.same(c)) { past.push(c); } }
    let ch: Vec<(usize, usize)> = s.steps.iter().enumerate().filter(|(_, q)| !q.opts.is_empty()).map(|(i, q)| (i, q.opts.len())).collect(); let all = ch.iter().fold(1usize, |a, c| a.saturating_mul(c.1)); ok(all <= 1024, "選択が多すぎます")?; ok(past.len() <= 8 && all << past.len() <= 8192, "依頼の「出現」に使う、前の話の条件が多すぎます")?;
    let mut ever = vec![false; s.steps.len()]; let mut seen_end = vec![false; s.ends.len()];
    for had in 0..1usize << past.len() {
        let was = |c: &Cond| past.iter().position(|x| x.same(c)).is_none_or(|i| had >> i & 1 != 0);
        // ありえない組み合わせと、そもそも挑めない人は考えない
        if past.iter().any(|a| was(a) && past.iter().any(|b| a.implies(b) && !was(b))) || !s.needs.iter().all(|n| n.of.iter().filter(|c| was(c) && !past.iter().any(|x| !was(x) && c.implies(x))).count() >= n.n as usize) { continue; }
    for k in 0..all { let mut pick = vec![0u8; s.steps.len()]; let mut k = k; for (i, n) in &ch { pick[*i] = (k % n) as u8 + 1; k /= n; } let mut done = vec![false; s.steps.len()];
        loop { let mut moved = false; for (i, q) in s.steps.iter().enumerate() { if !done[i] && q.needs.iter().all(|n| n.of.iter().filter(|c| match c.kind { C_STEP => done[c.a as usize], C_CHOICE => done[c.a as usize] && pick[c.a as usize] as i32 == c.b + 1, _ => was(c) }).count() >= n.n as usize) { done[i] = true; moved = true; } } if !moved { break; } }
        ok(done[goal], format!("{}ゴール「{}」にたどり着けません", if had + 1 == 1 << past.len() { "選び方によっては" } else { "前の話のクリアや結末によっては" }, s.steps[goal].name))?; for i in 0..done.len() { ever[i] |= done[i]; }
        for (e, x) in s.ends.iter().zip(&mut seen_end) { *x |= e.needs.iter().all(|n| n.of.iter().filter(|c| match c.kind { C_STEP => done[c.a as usize], C_CHOICE => done[c.a as usize] && pick[c.a as usize] as i32 == c.b + 1, _ => was(c) }).count() >= n.n as usize); } } }
    if let Some(i) = ever.iter().position(|e| !e) { return Err(format!("依頼「{}」は、どうやっても出てきません", s.steps[i].name)); } if let Some(i) = seen_end.iter().position(|e| !e) { return Err(format!("結末「{}」は、どうやっても見られません", s.ends[i].name)); } Ok(())
}

// ---- 文にする ----
impl Scenario {
    pub fn goal(&self) -> usize { self.steps.iter().position(|q| q.goal).unwrap_or(0) }
    pub fn cond_text(&self, c: &Cond) -> String { match c.kind {
        C_RANK => format!("{}級以上", RANK[c.a as usize]), C_LV => format!("Lv{}以上", c.a), C_BOSS => format!("{}のぬしに勝つ", DUNGEON[c.a as usize].name), C_QUESTS => format!("ギルドの依頼を{}件達成", c.a), C_KILLS => format!("{}を通算{}匹たおす", SPECIES[c.a as usize].name, c.b), C_ABYSS => format!("底なしの穴の{}階へ行く", c.a),
        C_TOWN => format!("{}をLv{}にする", PLACE[c.a as usize], c.b), C_CLEARED => format!("「{}」をクリア", c.t), C_ENDING => format!("「{}」の結末「{}」", c.ending().1, c.ending().0), C_CLEARS => format!("シナリオを{}つクリア", c.a), C_DAY => format!("{}日目をむかえる", c.a), C_STEP => format!("「{}」をすませる", self.steps[c.a as usize].name), _ => format!("「{}」の選択", self.steps[c.a as usize].name) } }
}
impl Step {
    pub fn goal_text(&self) -> String {
        if !self.say.is_empty() { return self.say.clone(); } let t = &self.task; let a = t.a as usize; let at = if t.d == ANYWHERE { String::new() } else { format!("{}で", DUNGEON[t.d as usize].name) }; let fl = if t.d == ANYWHERE { String::new() } else { format!("{} 地下{}階", DUNGEON[t.d as usize].name, t.f) };
        match t.kind { T_HUNT => format!("{}{}を{}匹たおす", at, SPECIES[a].name, t.n), T_ANY => format!("{}スライムを{}匹たおす", at, t.n), T_VARIANT => format!("{}変わったスライムを{}匹たおす", at, t.n), T_CHEST => format!("{}宝箱を{}個あける", at, t.n), T_FLOOR => format!("{}へ行く", fl), T_BOSS => format!("{}のぬしに勝つ", DUNGEON[t.d as usize].name),
            T_FIND => format!("{}をさがす", fl), T_DUEL => format!("{}で「{}」に勝つ", fl, self.duel.as_ref().map_or("", |d| &d.name)), T_TALK => format!("{}をたずねる", PLACE[a]), T_CHOICE => "ギルドで どうするか決める".to_string(), T_GOLD => format!("{}Gをおさめる", t.n), T_GOO => format!("スライムゼリーを{}個おさめる", t.n), T_GEM => format!("宝石を{}個おさめる", t.n),
            T_HERB => format!("{}を{}本おさめる", HERB[a], t.n), T_ORE => format!("{}の鉱石を{}個おさめる", TIER[a], t.n), T_CORE => format!("{}の核Lv{}を{}個おさめる", CORE_NAME[a], t.b, t.n), T_ITEM => format!("{}を{}個おさめる", ITEM[a].name, t.n), _ => format!("{}の{}(より良い素材でも可)をおさめる", TIER[t.b as usize], KIND[a]) }
    }
    /// ギルドで渡すもの
    pub fn deliver(&self) -> bool { self.task.kind >= T_GOLD }
    pub fn reward_text(&self) -> String { self.reward.iter().map(|r| r.text()).collect::<Vec<_>>().join("  ") }
}
impl Reward {
    pub fn text(&self) -> String { let a = self.a as usize; match self.kind { R_GOLD => format!("{}G", self.n), R_GP => format!("+{}pt", self.n), R_ITEM => format!("{}×{}", ITEM[a].name, self.n), R_ORE => format!("{}の鉱石×{}", TIER[a], self.n), R_GEM => format!("宝石×{}", self.n), R_CORE => format!("{}の核Lv{}×{}", CORE_NAME[a], self.b, self.n), _ => self.gear().name() } }
    fn gear(&self) -> Gear { let mut g = Gear::new(self.a, self.b); g.affix = self.c; g.plus = self.n as u8; g }
    fn give(&self, p: &mut Player) { let a = self.a as usize; match self.kind { R_GOLD => p.gold += self.n, R_GP => p.gp += self.n, /* ほうびは、かばんがいっぱいでも受け取れる */ R_ITEM => p.items[a] += self.n, R_ORE => { p.ore[a] += self.n; p.ore_seen[a] = true } R_GEM => p.gem += self.n, R_CORE => for _ in 0..self.n { p.add_core(a, self.b as usize) }, _ => p.bag.push(self.gear()) } }
}

// ---- 進める ----
pub fn met(p: &Player, run: Option<&Run>, c: &Cond) -> bool { match c.kind {
    C_RANK => p.rank as i32 >= c.a, C_LV => p.lv >= c.a, C_BOSS => p.boss[c.a as usize] > 0, C_QUESTS => p.quest_done >= c.a, C_KILLS => p.kills[c.a as usize] >= c.b, C_ABYSS => p.abyss >= c.a, C_TOWN => p.town[c.a as usize] as i32 >= c.b,
    C_CLEARED => medal(p, &c.s).is_some(), C_ENDING => medal(p, &c.s).is_some_and(|m| m.ends.iter().any(|e| e.0 == c.ending().0)), C_CLEARS => p.ex.0.medals.len() as i32 >= c.a, C_DAY => p.day >= c.a, C_STEP => run.is_some_and(|r| r.done[c.a as usize]), _ => run.is_some_and(|r| r.done[c.a as usize] && r.choice[c.a as usize] as i32 == c.b + 1) } }
pub fn need(p: &Player, run: Option<&Run>, n: &Need) -> bool { n.of.iter().filter(|c| met(p, run, c)).count() >= n.n as usize }
/// いま挑めるか
pub fn can_start(p: &Player, s: &Scenario) -> bool { p.rank >= MIN_RANK && p.town[GUILD] >= guild_lv(s.stars) && s.needs.iter().all(|n| need(p, None, n)) }
pub fn medal<'a>(p: &'a Player, id: &str) -> Option<&'a Medal> { p.ex.0.medals.iter().find(|m| m.id == id) }

/// 依頼の見え方
#[derive(Clone, Copy, PartialEq, Debug)] pub enum View { Done, Open, /** 手がかりだけ見える */ Hint, Hidden }
impl Run {
    pub fn view(&self, i: usize) -> View { if self.done[i] { View::Done } else if self.open[i] { View::Open } else if self.s.0.steps[i].goal || !self.s.0.steps[i].hint.is_empty() { View::Hint } else { View::Hidden } }
    pub fn days(&self, p: &Player) -> i32 { p.day - self.day + 1 }
    pub fn have(&self, p: &Player, i: usize) -> i32 { let t = &self.s.0.steps[i].task; let a = t.a as usize; match t.kind { T_GOLD => p.gold, T_GOO => p.goo, T_GEM => p.gem, T_HERB => p.herb[a], T_ORE => p.ore[a], T_CORE => p.cores[a][t.b as usize - 1] as i32, T_ITEM => p.items[a], T_GEAR => pick_gear(p, t).is_some() as i32, _ => self.prog[i] } }
    /// ゴールが出てくるまでの進み (すんだ数, 要る数)
    pub fn toward(&self, p: &Player) -> (usize, usize) { let g = &self.s.0.steps[self.s.0.goal()]; g.needs.iter().fold((0, 0), |(a, b), n| (a + n.of.iter().filter(|c| met(p, Some(self), c)).count().min(n.n as usize), b + n.n as usize)) }
    fn live(&self) -> impl Iterator<Item = usize> + '_ { (0..self.done.len()).filter(|i| self.open[*i] && !self.done[*i]) }
    pub fn finished(&self) -> bool { self.done[self.s.0.goal()] }
}
/// 渡す装備。荷物の中で、条件に合ういちばん下のもの
pub fn pick_gear(p: &Player, t: &Task) -> Option<usize> { p.bag.iter().enumerate().filter(|(_, g)| g.kind as i32 == t.a && g.tier as i32 >= t.b).min_by_key(|(_, g)| (g.tier, g.plus, g.affix > 0)).map(|x| x.0) }

/// 引き受ける
pub fn start(p: &mut Player, s: &Scenario) {
    let n = s.steps.len(); p.ex.0.run = Some(Run { s: Sealed(s.clone()), day: p.day, open: vec![false; n], done: vec![false; n], prog: vec![0; n], choice: vec![0; n] }); p.ex.0.news.clear(); reveal(p, true);
}
pub fn give_up(p: &mut Player) { p.ex.0.run = None; p.ex.0.news.clear(); }
fn reveal(p: &mut Player, first: bool) {
    let Some(r) = &p.ex.0.run else { return }; let v: Vec<usize> = (0..r.done.len()).filter(|i| !r.open[*i] && r.s.0.steps[*i].needs.iter().all(|n| need(p, Some(r), n))).collect(); if v.is_empty() { return; }
    let r = p.ex.0.run.as_mut().unwrap(); let mut names = vec![]; for i in v { r.open[i] = true; let q = &r.s.0.steps[i]; names.push(if q.goal { format!("ゴールへの道がひらけた！\n「{}」 {}", q.name, q.goal_text()) } else { format!("あたらしい依頼「{}」\n{}", q.name, q.goal_text()) }); } if !first { p.ex.0.news.extend(names); }
}
fn first_time(p: &Player, id: &str) -> bool { medal(p, id).is_none() }
fn complete(p: &mut Player, i: usize) {
    let Some(r) = p.ex.0.run.as_mut() else { return }; if r.done[i] || !r.open[i] { return; } r.done[i] = true; let q = r.s.0.steps[i].clone(); let id = r.s.0.id.clone(); let mut v = q.done.clone();
    if r.choice[i] > 0 { let s = &q.opts[r.choice[i] as usize - 1].1; if !s.is_empty() { v.insert(0, s.clone()); } }
    // 二度目からは、お金だけを半分わたす
    let first = first_time(p, &id); let rw: Vec<Reward> = q.reward.iter().filter(|r| first || r.kind == R_GOLD).cloned().map(|mut r| { if !first { r.n = (r.n / 2).max(1); } r }).collect(); for r in &rw { r.give(p); }
    let mut s = format!("「{}」をなしとげた！", q.name); if !rw.is_empty() { s += &format!("\nほうび {}", rw.iter().map(|r| r.text()).collect::<Vec<_>>().join("  ")); } if q.goal { s += "\nギルドへもどって報告しよう。"; } v.push(s); p.ex.0.news.extend(v); reveal(p, false);
}
/// 条件に合う依頼を進め、数がそろったものを終わらせる
fn bump(p: &mut Player, f: impl Fn(&Task) -> bool) {
    let Some(r) = p.ex.0.run.as_mut() else { return }; let hit: Vec<usize> = r.live().filter(|i| f(&r.s.0.steps[*i].task)).collect();
    for i in hit { let r = p.ex.0.run.as_mut().unwrap(); r.prog[i] += 1; if r.prog[i] >= r.s.0.steps[i].task.n { complete(p, i); } }
}
fn here(t: &Task, d: usize) -> bool { t.d == ANYWHERE || t.d as usize == d }
/// duel: シナリオの決闘の相手(その場所のぬしとは数えない)
pub fn on_kill(p: &mut Player, sp: usize, var: bool, d: usize, duel: bool) { bump(p, |t| here(t, d) && match t.kind { T_HUNT => t.a as usize == sp && !duel, T_ANY => true, T_VARIANT => var, T_BOSS => !duel && sp == BOSS0 + d, _ => false }); }
pub fn on_floor(p: &mut Player, d: usize, f: i32) { bump(p, |t| t.kind == T_FLOOR && t.d as usize == d && f >= t.f); }
pub fn on_chest(p: &mut Player, d: usize) { bump(p, |t| t.kind == T_CHEST && here(t, d)); }
pub fn on_visit(p: &mut Player, place: usize) { bump(p, |t| t.kind == T_TALK && t.a as usize == place); }
/// 見つけた・決闘に勝った
pub fn on_reach(p: &mut Player, i: usize) { if p.ex.0.run.as_ref().is_some_and(|r| i < r.done.len() && matches!(r.s.0.steps[i].task.kind, T_FIND | T_DUEL)) { complete(p, i); } }
/// ギルドで渡す
pub fn hand_in(p: &mut Player, i: usize) -> bool {
    let Some(r) = &p.ex.0.run else { return false }; let q = &r.s.0.steps[i]; if !r.open[i] || r.done[i] || !q.deliver() || r.have(p, i) < q.task.n { return false; } let t = q.task.clone(); let a = t.a as usize;
    match t.kind { T_GOLD => p.gold -= t.n, T_GOO => p.goo -= t.n, T_GEM => p.gem -= t.n, T_HERB => p.herb[a] -= t.n, T_ORE => p.ore[a] -= t.n, T_CORE => p.cores[a][t.b as usize - 1] -= t.n as u8, T_ITEM => p.items[a] -= t.n, _ => { let k = pick_gear(p, &t).unwrap(); let g = p.bag.remove(k); crate::town::back_cores(p, &g); } } complete(p, i); true
}
pub fn choose(p: &mut Player, i: usize, k: usize) { if let Some(r) = p.ex.0.run.as_mut() { if r.open[i] && !r.done[i] && k < r.s.0.steps[i].opts.len() { r.choice[i] = k as u8 + 1; complete(p, i); } } }
/// たまった知らせを受け取る
pub fn take_news(p: &mut Player) -> Vec<String> { if p.ex.0.run.is_some() { reveal(p, false); } core::mem::take(&mut p.ex.0.news) }
/// いまのシナリオで聞けるうわさ
pub fn rumors(p: &Player) -> Vec<&str> { p.ex.0.run.as_ref().map_or(vec![], |r| (0..r.done.len()).filter(|i| !r.done[*i]).map(|i| r.s.0.steps[i].rumor.as_str()).filter(|s| !s.is_empty()).collect()) }
/// 新しく貼り出されたシナリオの名前(一度だけ知らせる)
pub fn posted(p: &mut Player, lib: &[Entry]) -> Vec<String> { let v: Vec<(String, String)> = lib.iter().filter(|e| !p.ex.0.told.contains(&e.s.id) && can_start(p, &e.s)).map(|e| (e.s.id.clone(), e.s.title.clone())).collect(); v.into_iter().map(|(i, t)| { p.ex.0.told.push(i); t }).collect() }
/// ギルドに入ったときと、支援したとき。新しく挑めるようになったものを知らせる
pub fn tell_posted(p: &mut Player, lib: &[Entry]) { let v = posted(p, lib); if !v.is_empty() { p.ex.0.news.push(format!("掲示板に シナリオが貼り出されている！\n{}", v.iter().take(6).map(|s| format!("「{}」", s)).collect::<Vec<_>>().join("\n"))); } }

/// 結び。勲章をわたして片づける。戻り値は勲章の番号・見た結末(名前と文)・はじめてか・格が上がったか
pub type Finish = (usize, (String, Vec<String>), bool, bool);
pub fn finish(p: &mut Player) -> Option<Finish> {
    let r = p.ex.0.run.take_if(|r| r.finished())?; let s = &r.s.0; let e = s.ends.iter().position(|e| e.needs.iter().all(|n| need(p, Some(&r), n))).unwrap_or(s.ends.len() - 1); let days = r.days(p);
    let extras = (0..r.done.len()).all(|i| !s.steps[i].extra || r.done[i]); let grade = 1 + extras as u8 + (days <= s.par) as u8; let end = (s.ends[e].name.clone(), s.ends[e].text.clone());
    p.ex.0.news.clear(); let ms = &mut p.ex.0.medals; let (at, new, up) = match ms.iter().position(|m| m.id == s.id) {
        Some(i) => { let m = &mut ms[i]; let up = grade > m.grade; m.grade = m.grade.max(grade); m.best = m.best.min(days); m.times += 1; m.all_ends = s.ends.len(); if !m.ends.iter().any(|x| x.0 == end.0) { m.ends.push(end.clone()); } (i, false, up) }
        None => { ms.push(Medal { id: s.id.clone(), title: s.title.clone(), stars: s.stars, badge: s.badge.clone(), award: s.award.clone(), grade, day: p.day, best: days, times: 1, ends: vec![end.clone()], all_ends: s.ends.len() }); (ms.len() - 1, true, true) } };
    Some((at, end, new, up))
}

// ---- 置き場所にあるシナリオ ----
#[derive(Clone)] pub struct Entry { pub s: Scenario, pub file: String, pub preset: bool }
/// ゲームに付いてくるシナリオ。ふつうのファイルとして置き場所に書き出され、ほかと同じように読まれる
pub static PRESET: &[&[u8]] = &[include_bytes!("../assets/scenarios/p1_pudding.slsc"), include_bytes!("../assets/scenarios/p2_vault.slsc"), include_bytes!("../assets/scenarios/p3_phantom.slsc"), include_bytes!("../assets/scenarios/p4_teaparty.slsc"), include_bytes!("../assets/scenarios/p5_song.slsc")];
pub fn file_name(id: &str) -> String { format!("{}.{}", id, EXT) }
/// 同じ印のものは、版の新しいほうを使う。戻り値: 一覧, 書き出すべきプリセット, 読めなかったファイル名
pub fn library(files: Vec<(String, Vec<u8>)>) -> (Vec<Entry>, Vec<(String, Vec<u8>)>, Vec<String>) {
    let (mut v, mut put, mut bad): (Vec<Entry>, _, _) = (vec![], vec![], vec![]);
    for (file, b) in files { match unpack(&b) { Ok(s) => match v.iter_mut().find(|e| e.s.id == s.id) { Some(e) => if s.ver > e.s.ver { *e = Entry { s, file, preset: false }; }, None => v.push(Entry { s, file, preset: false }) }, Err(_) => bad.push(file) } }
    for b in PRESET { let Ok(s) = unpack(b) else { continue }; let file = file_name(&s.id); match v.iter_mut().find(|e| e.s.id == s.id) { Some(e) if e.s.ver >= s.ver => e.preset = true, Some(e) => { put.push((file.clone(), b.to_vec())); *e = Entry { s, file, preset: true }; } None => { put.push((file.clone(), b.to_vec())); v.push(Entry { s, file, preset: true }); } } }
    v.sort_by(|a, b| (a.s.stars, a.s.rec, &a.s.title).cmp(&(b.s.stars, b.s.rec, &b.s.title))); (v, put, bad)
}
