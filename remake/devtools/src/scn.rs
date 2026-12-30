//! シナリオを書くための道具。文章のファイル(.txt)を検査して、ゲームが読む形(.slsc)にする。書き方は scenarios/README.md。
use slime_core::{data::*, scenario::*};
type R<T> = Result<T, String>;
pub const COLOR: [&str; 16] = ["黒", "紺", "灰", "墨", "白", "茶", "赤", "橙", "黄", "緑", "黄緑", "藍", "水", "紫", "土", "砂"];
fn at(v: &[&str], s: &str, what: &str) -> R<usize> { v.iter().position(|x| *x == s).ok_or_else(|| format!("{what}「{s}」がわかりません。使えるもの: {}", v.join("・"))) }
fn num(s: &str) -> R<i32> { let t: String = s.trim().chars().map(|c| if ('０'..='９').contains(&c) { (b'0' + (c as u32 - '０' as u32) as u8) as char } else { c }).collect(); t.trim_end_matches(['個', '匹', '本', '日', '階', 'G']).trim_start_matches(['+', '×']).trim_end_matches("pt").trim_start_matches("Lv").parse().map_err(|_| format!("「{s}」は数ではありません")) }
fn species(s: &str) -> R<usize> { let v: Vec<&str> = SPECIES.iter().map(|x| x.name).collect(); at(&v, s, "スライム") }
fn dungeon(s: &str) -> R<usize> { let v: Vec<&str> = DUNGEON.iter().map(|x| x.name).collect(); at(&v, s, "ダンジョン") }
fn item(s: &str) -> R<usize> { let v: Vec<&str> = ITEM.iter().map(|x| x.name).collect(); at(&v, s, "道具") }
/// 「場所 3階」
fn place(s: &str) -> R<(u8, i32)> { let w: Vec<&str> = s.split_whitespace().collect(); Ok((dungeon(w.first().ok_or("場所がありません")?)? as u8, match w.get(1) { Some(f) => num(f.trim_start_matches("地下"))?, None => 0 })) }

struct Sec { kind: String, key: String, line: usize, v: Vec<(String, String, usize)> }
impl Sec {
    fn all(&self, k: &str) -> Vec<String> { self.v.iter().filter(|x| x.0 == k).map(|x| x.1.clone()).collect() }
    fn get(&self, k: &str) -> Option<String> { let v = self.all(k); if v.is_empty() { None } else { Some(v.join("\n")) } }
    fn must(&self, k: &str) -> R<String> { self.get(k).ok_or_else(|| format!("{}行目の[{} {}]に「{k}」がありません", self.line, self.kind, self.key)) }
    fn known(&self, ks: &[&str]) -> R<()> { for x in &self.v { if !ks.contains(&x.0.as_str()) { return Err(format!("{}行目: 「{}」という項目はありません。使えるもの: {}", x.2, x.0, ks.join("・"))); } } Ok(()) }
}
fn read(t: &str) -> R<Vec<Sec>> {
    let mut v: Vec<Sec> = vec![]; let mut art = false;
    for (n, l) in t.trim_start_matches('\u{feff}').lines().enumerate() { let n = n + 1; let l = l.trim(); if l.is_empty() || l.starts_with('#') { continue; }
        if let Some(h) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) { let (k, r) = h.split_once(char::is_whitespace).unwrap_or((h, "")); v.push(Sec { kind: k.into(), key: r.trim().into(), line: n, v: vec![] }); art = k == "図柄"; continue; }
        let s = v.last_mut().ok_or(format!("{n}行目: 先に [シナリオ] と書いてください"))?; if art { s.v.push(("絵".into(), l.into(), n)); continue; }
        let (k, x) = l.split_once(['=', '＝']).ok_or(format!("{n}行目: 「項目 = 中身」の形で書いてください"))?; s.v.push((k.trim().into(), x.trim().replace("\\n", "\n"), n)); } Ok(v)
}
struct Names { steps: Vec<(String, Vec<String>)> }
fn cond(s: &str, nm: &Names) -> R<Cond> {
    let w: Vec<&str> = s.split_whitespace().collect(); let g = |i: usize| w.get(i).copied().ok_or_else(|| format!("条件「{s}」が途中で終わっています")); let step = |k: &str| nm.steps.iter().position(|x| x.0 == k).ok_or_else(|| format!("条件「{s}」の依頼「{k}」がありません"));
    let c = |kind, a: usize, b: i32| Cond { kind, a: a as i32, b, s: String::new(), t: String::new() };
    Ok(match g(0)? { "級" => c(C_RANK, at(&RANK, g(1)?, "級")?, 0), "Lv" => c(C_LV, num(g(1)?)? as usize, 0), "ぬし" => c(C_BOSS, dungeon(g(1)?)?, 0), "依頼達成" => c(C_QUESTS, num(g(1)?)? as usize, 0), "討伐" => c(C_KILLS, species(g(1)?)?, num(g(2)?)?), "最深" => c(C_ABYSS, num(g(1)?)? as usize, 0),
        "店" => c(C_TOWN, at(&PLACE[..5], g(1)?, "店")?, num(g(2)?)?), "クリア" => Cond { s: g(1)?.into(), t: w[2..].join(" "), ..c(C_CLEARED, 0, 0) }, "結末" => { let (e, t) = s.trim().strip_prefix("結末").unwrap().trim().strip_prefix(g(1)?).unwrap().split_once(['/', '／']).ok_or_else(|| format!("条件「{s}」は「結末 印 結末の名前 / 題名」と書きます"))?; Cond { s: g(1)?.into(), t: format!("{}/{}", e.trim(), t.trim()), ..c(C_ENDING, 0, 0) } }
        "クリア数" => c(C_CLEARS, num(g(1)?)? as usize, 0), "日数" => c(C_DAY, num(g(1)?)? as usize, 0),
        "済" => c(C_STEP, step(g(1)?)?, 0), "選択" => { let i = step(g(1)?)?; let k = num(g(2)?)?; if k < 1 || k as usize > nm.steps[i].1.len() { return Err(format!("条件「{s}」の選択肢の番号が範囲の外です")); } c(C_CHOICE, i, k - 1) } x => return Err(format!("条件「{x}」がわかりません")) })
}
/// 「; 」で区切ったものはすべて必要。「2つ(…, …)」はそのうち二つ、「どれか(…, …)」は一つ
fn needs(v: Vec<String>, nm: &Names) -> R<Vec<Need>> {
    let mut o = vec![]; for s in v { for s in s.split([';', '；']).map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if let Some((h, r)) = s.split_once(['(', '（']) { let r = r.trim_end_matches([')', '）']); let n = if h.trim() == "どれか" { 1 } else { num(h.trim().trim_end_matches('つ'))? }; let of: R<Vec<Cond>> = r.split([',', '、']).map(|c| cond(c.trim(), nm)).collect(); o.push(Need { n: n as u8, of: of? }); } else { o.push(Need { n: 1, of: vec![cond(s, nm)?] }); } } } Ok(o)
}
fn task(s: &str) -> R<Task> {
    let (s, d) = match s.split_once(['@', '＠']) { Some((a, b)) => (a.trim(), Some(place(b.trim())?)), None => (s, None) }; let w: Vec<&str> = s.split_whitespace().collect(); let g = |i: usize| w.get(i).copied().ok_or_else(|| format!("すること「{s}」が途中で終わっています")); let here = |k: &str| d.ok_or_else(|| format!("「{k}」には @場所 が要ります"));
    let t = |kind, a: usize, b: i32, n: i32| Task { kind, a: a as i32, b, n, d: d.map_or(ANYWHERE, |x| x.0), f: d.map_or(0, |x| x.1) };
    Ok(match g(0)? { "たおす" => match g(1)? { "なんでも" => t(T_ANY, 0, 0, num(g(2)?)?), "変わり種" => t(T_VARIANT, 0, 0, num(g(2)?)?), x => t(T_HUNT, species(x)?, 0, num(g(2)?)?) }, "宝箱" => t(T_CHEST, 0, 0, num(g(1)?)?), "行く" => { here("行く")?; t(T_FLOOR, 0, 0, 1) } "ぬし" => { here("ぬし")?; t(T_BOSS, 0, 0, 1) }
        "さがす" => { here("さがす")?; t(T_FIND, LOOK.iter().position(|x| x.0 == *w.get(1).unwrap_or(&"人")).ok_or("さがすものは 人・石碑・箱・草・泉・焚き火 のどれかです")?, 0, 1) } "決闘" => { here("決闘")?; t(T_DUEL, 0, 0, 1) } "たずねる" => t(T_TALK, at(&PLACE[..5], g(1)?, "店")?, 0, 1), "えらぶ" => t(T_CHOICE, 0, 0, 1),
        "渡す" => match g(1)? { "お金" => t(T_GOLD, 0, 0, num(g(2)?)?), "ゼリー" => t(T_GOO, 0, 0, num(g(2)?)?), "宝石" => t(T_GEM, 0, 0, num(g(2)?)?), "鉱石" => t(T_ORE, at(&TIER, g(2)?, "素材")?, 0, num(g(3)?)?), "核" => t(T_CORE, at(&CORE_NAME, g(2)?, "核")?, num(g(3)?)?, num(g(4)?)?), "装備" => t(T_GEAR, at(&KIND, g(2)?, "装備")?, at(&TIER, g(3)?, "素材")? as i32, 1),
            x => if let Some(i) = HERB.iter().position(|h| *h == x) { t(T_HERB, i, 0, num(g(2)?)?) } else { t(T_ITEM, item(x)?, 0, num(g(2)?)?) } },
        x => return Err(format!("すること「{x}」がわかりません。使えるもの: たおす・宝箱・行く・ぬし・さがす・決闘・たずねる・えらぶ・渡す")) })
}
fn rewards(s: &str) -> R<Vec<Reward>> { s.split([',', '、', '\n']).map(|s| s.trim()).filter(|s| !s.is_empty()).map(|s| { let w: Vec<&str> = s.split_whitespace().collect(); let r = |kind, a: usize, b: i32, c: usize, n: i32| Reward { kind, a: a as u8, b: b as u8, c: c as u8, n }; let g = |i: usize| w.get(i).copied().ok_or_else(|| format!("ほうび「{s}」が途中で終わっています"));
    Ok(match g(0)? { "お金" => r(R_GOLD, 0, 0, 0, num(g(1)?)?), "ポイント" => r(R_GP, 0, 0, 0, num(g(1)?)?), "宝石" => r(R_GEM, 0, 0, 0, num(g(1)?)?), "鉱石" => r(R_ORE, at(&TIER, g(1)?, "素材")?, 0, 0, num(g(2)?)?), "核" => r(R_CORE, at(&CORE_NAME, g(1)?, "核")?, num(g(2)?)?, 0, num(g(3)?)?),
        "装備" => { let v: Vec<&str> = AFFIX.iter().map(|x| x.0).collect(); r(R_GEAR, at(&KIND, g(1)?, "装備")?, at(&TIER, g(2)?, "素材")? as i32, match w.get(4) { Some(a) => at(&v, a, "銘")?, None => 0 }, match w.get(3) { Some(n) => num(n)?, None => 0 }) } x => r(R_ITEM, item(x)?, 0, 0, num(w.get(1).unwrap_or(&"1"))?) }) }).collect() }
fn duel(s: &Sec) -> R<Option<Duel>> {
    let Some(d) = s.get("相手") else { return Ok(None) }; let w: Vec<&str> = d.split('/').map(|x| x.trim()).collect(); if w.len() < 3 { return Err("相手は「名前 / スライムの種類 / Lv20 体力600 攻撃120 守り100 / 手下, 手下」と書きます".into()); }
    let mut u = Duel { name: w[0].into(), sp: species(w[1])?, lv: 0, hp: 600, atk: 120, def: 100, mates: vec![], word: s.get("せりふ").unwrap_or_default() }; for x in w[2].split_whitespace() { if let Some(n) = x.strip_prefix("Lv") { u.lv = num(n)?; } else if let Some(n) = x.strip_prefix("体力") { u.hp = num(n)?; } else if let Some(n) = x.strip_prefix("攻撃") { u.atk = num(n)?; } else if let Some(n) = x.strip_prefix("守り") { u.def = num(n)?; } else { return Err(format!("相手の「{x}」がわかりません")); } }
    if let Some(m) = w.get(3) { for x in m.split([',', '、']).map(|x| x.trim()).filter(|x| !x.is_empty()) { u.mates.push(species(x)?); } } Ok(Some(u))
}
pub fn compile(t: &str) -> R<Scenario> {
    let v = read(t)?; let one = |k: &str| v.iter().find(|s| s.kind == k); let h = one("シナリオ").ok_or("[シナリオ] がありません")?; h.known(&["印", "版", "題名", "作者", "難易度", "推奨", "目安", "条件", "前書き", "勲章", "称号"])?;
    if let Some(s) = v.iter().find(|s| !["シナリオ", "依頼", "ゴール", "結末", "図柄"].contains(&s.kind.as_str())) { return Err(format!("{}行目: [{}] はありません", s.line, s.kind)); }
    let qs: Vec<&Sec> = v.iter().filter(|s| s.kind == "依頼" || s.kind == "ゴール").collect(); let nm = Names { steps: qs.iter().map(|s| (s.key.clone(), s.all("選択肢"))).collect() }; for (i, q) in qs.iter().enumerate() { if q.key.is_empty() || qs[..i].iter().any(|x| x.key == q.key) { return Err(format!("{}行目: [依頼 …] の呼び名「{}」が空か、重なっています", q.line, q.key)); } }
    let mut steps = vec![]; for q in &qs { let f = || -> R<Step> { q.known(&["名前", "依頼主", "おまけ", "文", "すること", "目的", "出現", "ヒント", "うわさ", "相手", "せりふ", "選択肢", "済", "ほうび"])?;
        Ok(Step { name: q.must("名前")?, client: q.get("依頼主").unwrap_or_default(), goal: q.kind == "ゴール", extra: q.get("おまけ").is_some_and(|s| s == "はい"), text: q.get("文").unwrap_or_default(), say: q.get("目的").unwrap_or_default(), hint: q.get("ヒント").unwrap_or_default(), rumor: q.get("うわさ").unwrap_or_default(),
            needs: needs(q.all("出現"), &nm)?, task: task(&q.must("すること")?)?, duel: duel(q)?, opts: q.all("選択肢").iter().map(|s| { let (a, b) = s.split_once(['→', '>']).unwrap_or((s, "")); (a.trim().to_string(), b.trim().to_string()) }).collect(), done: q.all("済"), reward: rewards(&q.get("ほうび").unwrap_or_default())? }) }; steps.push(f().map_err(|e| format!("[{} {}] {e}", q.kind, q.key))?); }
    let mut ends = vec![]; for e in v.iter().filter(|s| s.kind == "結末") { e.known(&["条件", "文"])?; if e.key.contains('/') || e.key.contains('／') { return Err(format!("{}行目: 結末の名前に「/」は使えません", e.line)); } ends.push(Ending { name: e.key.clone(), needs: needs(e.all("条件"), &nm).map_err(|x| format!("[結末 {}] {x}", e.key))?, text: e.all("文") }); }
    let b = h.must("勲章")?; let w: Vec<&str> = b.split_whitespace().collect(); if w.len() < 3 { return Err("勲章は「形 地の色 影の色 絵の名前」と書きます".into()); } let mut art = vec![];
    if let Some(a) = one("図柄") { let l = a.all("絵"); if l.len() != 24 || l.iter().any(|x| x.chars().count() != 24) { return Err("図柄は24文字を24行並べてください".into()); } let p: R<Vec<u8>> = l.iter().flat_map(|x| x.chars().collect::<Vec<_>>()).map(|c| if c == '.' { Ok(0) } else { c.to_digit(16).map(|d| d as u8).ok_or(format!("図柄の「{c}」が使えません(. と 1〜9・a〜f)")) }).collect(); art = p?.chunks(2).map(|c| c[0] << 4 | c[1]).collect(); }
    let badge = Badge { shape: at(&SHAPE, w[0], "形")? as u8, c1: at(&COLOR, w[1], "色")? as u8, c2: at(&COLOR, w[2], "色")? as u8, emblem: w.get(3).unwrap_or(&"quest").to_string(), art };
    let a = h.must("称号")?; let (n, e) = a.split_once('/').ok_or("称号は「名前 / 働き 数」と書きます")?; let (k, x) = e.trim().rsplit_once(char::is_whitespace).ok_or("称号は「名前 / 働き 数」と書きます")?; let ks: Vec<&str> = AWARD.iter().map(|x| x.0).collect(); let award = Award { name: n.trim().into(), kind: at(&ks, k.trim(), "称号の働き")? as u8, v: num(x)? };
    let s = Scenario { id: h.must("印")?, ver: num(&h.get("版").unwrap_or("1".into()))?.clamp(1, 65535) as u16, title: h.must("題名")?, author: h.get("作者").unwrap_or("名無し".into()), stars: num(&h.must("難易度")?)?.clamp(0, 99) as u8, rec: at(&RANK, h.must("推奨")?.trim_end_matches('級'), "級")?, par: num(&h.must("目安")?)?, intro: h.all("前書き"), needs: needs(h.all("条件"), &Names { steps: vec![] })?, steps, ends, badge, award };
    check(&s)?; if let Some(c) = t.lines().filter(|l| !l.trim_start().starts_with('#')).flat_map(|l| l.chars()).find(|c| (*c as u32) > 126 && !slime_core::gfx::has_glyph(*c) && !matches!(*c, '\u{feff}' | '＝' | '；' | '＠' | '（' | '）' | '０'..='９')) { return Err(format!("「{c}」はゲームの文字にありません")); } Ok(s)
}
/// 試し用: 結末で枝分かれする続きもの。[一話目, 続編A, 続編B]
pub const SAGA: [&str; 3] = {
    macro_rules! t { ($id:literal, $title:literal, $need:literal, $mid:literal, $goal:literal, $end:literal) => { concat!("[シナリオ]\n印 = ", $id, "\n題名 = ", $title, "\n難易度 = 1\n推奨 = C\n目安 = 3日\n前書き = 旅のはじまり。\n", $need, "勲章 = 盾 藍 紺 coin\n称号 = 旅人 / お金 5\n[依頼 a]\n名前 = 宿屋で聞く\nすること = たずねる 宿屋\n", $mid, "[ゴール g]\n名前 = 鍛冶屋へ\n出現 = ", $goal, "\nすること = たずねる 鍛冶屋\n", $end) } }
    [t!("saga1", "竜の卵1", "", "[依頼 b]\n名前 = 卵をどうする\n出現 = 済 a\nすること = えらぶ\n選択肢 = かえす → あ\n選択肢 = 売る → い\n", "済 b", "[結末 卵をかえした]\n条件 = 選択 b 1\n文 = あ\n[結末 卵を売った]\n文 = い\n"),
     t!("saga2a", "竜の卵2 空の道", "条件 = 結末 saga1 卵をかえした / 竜の卵1\n", "", "済 a", "[結末 おわり]\n文 = あ\n"),
     t!("saga2b", "竜の卵2 金の道", "条件 = 結末 saga1 卵を売った / 竜の卵1\n", "", "済 a", "[結末 おわり]\n文 = あ\n")]
};
/// 条件に書いた前の話が同じフォルダにあれば、結末の名前と題名が合っているか確かめる。返り値は、見つからなかった印
pub fn series(s: &Scenario, dir: &std::path::Path) -> R<Vec<String>> {
    let mut near = vec![]; for f in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")) { if let Some(v) = std::fs::read_to_string(f).ok().and_then(|t| read(&t).ok()) { near.push(v); } }
    let mut lost: Vec<String> = vec![]; for c in s.needs.iter().chain(s.steps.iter().flat_map(|q| &q.needs)).chain(s.ends.iter().flat_map(|e| &e.needs)).flat_map(|n| &n.of).filter(|c| matches!(c.kind, C_CLEARED | C_ENDING)) {
        let Some((v, h)) = near.iter().find_map(|v| v.iter().find(|x| x.kind == "シナリオ" && x.get("印").as_deref() == Some(&c.s)).map(|h| (v, h))) else { if !lost.contains(&c.s) { lost.push(c.s.clone()); } continue };
        let t = if c.kind == C_ENDING { c.ending().1 } else { &c.t }; let real = h.get("題名").unwrap_or_default(); if t != real { return Err(format!("条件に書いた {} の題名「{t}」が、そのシナリオの題名「{real}」と違います", c.s)); }
        if c.kind == C_ENDING { let v: Vec<&str> = v.iter().filter(|x| x.kind == "結末").map(|x| x.key.as_str()).collect(); at(&v, c.ending().0, &format!("{} の結末", c.s))?; } } Ok(lost)
}
pub fn build(src: &std::path::Path, out: Option<&std::path::Path>) -> R<std::path::PathBuf> {
    let t = std::fs::read_to_string(src).map_err(|e| format!("{}: {e}", src.display()))?; let s = compile(&t)?; let lost = series(&s, src.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(".".as_ref()))?; let b = pack(&s); if b.len() > MAX_FILE { return Err("大きすぎます".into()); }
    let o = match out { Some(o) if o.is_dir() => o.join(file_name(&s.id)), Some(o) => o.into(), None => src.with_file_name(file_name(&s.id)) }; std::fs::write(&o, &b).map_err(|e| format!("{}: {e}", o.display()))?; unpack(&b)?;
    println!("{}  「{}」 難易度{} 推奨{}級 依頼{} 結末{} {}バイト", o.display(), s.title, s.stars, RANK[s.rec], s.steps.len(), s.ends.len(), b.len()); for i in lost { println!("  注意: 条件にある {i} の文章が同じフォルダにないので、題名と結末の名前は確かめていません"); } Ok(o)
}
/// 書くときに使える名前の一覧
fn words() { let p = |k: &str, v: Vec<&str>| println!("■ {k}\n  {}", v.join("・")); p("スライム", SPECIES.iter().map(|x| x.name).collect()); p("場所", DUNGEON.iter().map(|x| x.name).collect()); p("店", PLACE[..5].to_vec()); p("さがすもの", LOOK.iter().map(|x| x.0).collect()); p("道具", ITEM.iter().map(|x| x.name).collect()); p("草", HERB.to_vec()); p("素材", TIER.to_vec()); p("装備", KIND.to_vec()); p("装備の銘", AFFIX.iter().map(|x| x.0).filter(|x| !x.is_empty()).collect()); p("核", CORE_NAME.to_vec()); p("勲章の形", SHAPE.to_vec()); p("色", COLOR.to_vec()); println!("■ 称号の働き(上限)"); for a in AWARD { println!("  {} {}", a.0, a.1); } }
/// ビルドに含めるプリセットを作り直す
pub fn presets() -> Vec<std::path::PathBuf> { let mut v: Vec<_> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../scenarios")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect(); v.sort(); v }
pub fn main(a: &[String]) {
    let r = match a { [f] if f == "words" => { words(); Ok(()) } [f] if f == "presets" => presets().iter().map(|p| build(p, Some(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../core/assets/scenarios"))))).collect::<R<Vec<_>>>().map(|_| ()), [f] => build(f.as_ref(), None).map(|_| ()), [f, o] => build(f.as_ref(), Some(o.as_ref())).map(|_| ()), _ => Err("使い方: devtools scenario 元.txt [出力先] | devtools scenario words | devtools scenario presets".into()) };
    if let Err(e) = r { eprintln!("エラー: {e}"); std::process::exit(1); }
}
