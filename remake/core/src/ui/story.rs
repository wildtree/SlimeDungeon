//! シナリオの画面: 掲示板(えらぶ)・進み具合・授与式・勲章の飾り棚。
use super::*; use crate::{data::*, player::*, scenario::*};

fn stars(n: u8) -> String { (0..5).map(|k| if k < n { '★' } else { '☆' }).collect() }
fn metal(grade: u8) -> [u8; 3] { match grade { 1 => [7, 5, 14], 2 => [4, 15, 2], 3 => [4, 8, 7], _ => [2, 3, 3] } }
/// 形の中か。u,v は中心から(-47..47)、r は大きさ(47で枠いっぱい)
fn inside(shape: u8, u: i32, v: i32, r: i32) -> bool {
    if r <= 0 { return false; } let q = u * u + v * v; const S: [(i32, i32); 5] = [(0, -100), (95, -31), (59, 81), (-59, 81), (-95, -31)]; const E: [(i32, i32); 8] = [(100, 0), (71, 71), (0, 100), (-71, 71), (-100, 0), (-71, -71), (0, -100), (71, -71)];
    match shape {
        1 => { let w = r * 86 / 100; u.abs() <= w && if v <= 0 { v >= -r * 88 / 100 } else { v < r && u * u * r <= w * w * (r - v) * (r + v) / r } }
        2 => q <= r * r && S.iter().filter(|(a, b)| -(u * a + v * b) <= r * 52).count() >= 4,
        3 => q * 10 <= r * r * 5 || E.iter().any(|(a, b)| { let (x, y) = (u - a * r * 66 / 10000, v - b * r * 66 / 10000); (x * x + y * y) * 100 <= r * r * 11 }),
        4 => v.abs() * 100 <= r * 88 && v.abs() * 50 + u.abs() * 87 <= r * 88,
        5 => u.abs() + v.abs() <= r * 118 / 100 && u.abs() <= r && v.abs() <= r,
        6 => q * 100 <= r * r * 68 || q <= r * r && E.iter().any(|(a, b)| u * a + v * b > 0 && (u * b - v * a).abs() <= r * 17),
        7 => { let (c, w) = (r * 26 / 100, r * 73 / 100); u * u + (v - c) * (v - c) <= w * w || v < 0 && v >= -r && u.abs() * r * 100 <= w * 88 * (v + r) }
        _ => q <= r * r,
    }
}
/// 勲章を描く。48x48をz倍。grade 0は、まだ持っていないものの影
pub fn badge(f: &mut Frame, x: i32, y: i32, z: i32, b: &Badge, grade: u8, t: u32) {
    let m = metal(grade); let glint = (t as i32 / 2) % 190 - 40;
    for j in 0..48 { for i in 0..48 { let (u, v) = (i * 2 - 47, j * 2 - 47); if !inside(b.shape, u, v, 47) { continue; } let lit = u + v < 0;
        let c = if !inside(b.shape, u, v, 43) { 0 } else if !inside(b.shape, u, v, 38) { m[if lit { 0 } else { 1 }] } else if !inside(b.shape, u, v, 34) { m[if lit { 1 } else { 2 }] } else if !inside(b.shape, u, v, 31) { 0 }
            else if grade == 0 { 3 } else if u + v > 8 && (i + j) & 1 == 0 || u + v > 40 { b.c2 } else { b.c1 };
        let c = if grade > 0 && c != 0 && (i + j - glint).abs() < 3 && (i * 3 + j) % 4 != 0 { 4 } else { c }; f.rect(x + i * z, y + j * z, z, z, c); } }
    if grade == 0 { if z > 1 { f.text_c(x + 24 * z, y + 24 * z - 8, "？", 2); } else { f.text_c(x + 24, y + 16, "？", 2); } return; }
    if b.art.len() == 288 { for k in 0..576usize { let p = b.art[k / 2]; let p = if k & 1 == 0 { p >> 4 } else { p & 15 }; if p > 0 { f.rect(x + (12 + k as i32 % 24) * z, y + (12 + k as i32 / 24) * z, z, z, p); } } }
    else if let Some(i) = img(&b.emblem) { let (ox, oy) = (24 - i.w / 2, 24 - i.h / 2); for r in 0..i.h { for c in 0..i.w { let p = i.data[(r * i.w + c) as usize]; if p < CLEAR { f.rect(x + (ox + c) * z, y + (oy + r) * z, z, z, p); } } } }
}
fn glitter(f: &mut Frame, x: i32, y: i32, w: i32, h: i32, t: u32, n: i32) { for k in 0..n { let a = (t as i32 / 3 + k * 23) % 60; if a > 8 { continue; } let s = (t as i32 / 180 + k) * 37; let (px, py) = (x + (s * 53 + k * 91).rem_euclid(w), y + (s * 29 + k * 47).rem_euclid(h)); let l = if a < 3 || a > 6 { 1 } else { 3 }; f.rect(px - l, py, l * 2 + 1, 1, 4); f.rect(px, py - l, 1, l * 2 + 1, 4); f.set(px, py, 8); } }

// ---- 掲示板 ----
pub struct Board { c: Cur, id: String }
impl Board { pub fn new() -> Self { Board { c: Cur::default(), id: String::new() } }
    fn extra(g: &G) -> Vec<&'static str> { let mut v = vec![]; if g.can_pick { v.push("ファイルから追加する"); } if g.can_open { v.push("置き場所をひらく"); } v } }
impl Scene for Board {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        g.song = "town"; let n = g.lib.len(); let ex = Self::extra(g);
        // 一覧が変わっても、見ていたもの(加えたばかりなら、それ)を指しつづける
        if let Some(id) = g.added.take() { self.id = id; } if let Some(k) = g.lib.iter().position(|e| e.s.id == self.id) { self.c.i = k; }
        let r = self.c.step(g, i, n + ex.len(), 15); self.id = g.lib.get(self.c.i).map_or(String::new(), |e| e.s.id.clone());
        if i.on.sub && self.c.i < n && !g.lib[self.c.i].preset { g.se("ok"); g.tale = g.lib[self.c.i].s.id.clone(); let s = format!("「{}」を置き場所から取りのぞきますか？ 勲章と、挑戦中の進み具合は残ります。", g.lib[self.c.i].s.title); return Go::Push(Ask::new(s, vec!["やめる", "取りのぞく"], |g, k| { if k == 1 { if let Some(i) = g.lib.iter().position(|e| e.s.id == g.tale) { let e = g.lib.remove(i); g.out.push(Out::DropScenario(e.file)); } } Go::Pop })); }
        match r { Pick::Back => Go::Pop, Pick::Ok(k) if k >= n => { g.se("ok"); g.out.push(if ex[k - n] == "置き場所をひらく" { Out::OpenFolder } else { Out::PickScenario }); Go::Stay }
            Pick::Ok(k) => { let s = g.lib[k].s.clone(); if g.p.ex.0.run.is_some() { g.se("no"); return Go::Push(Msg::one("いま挑んでいるシナリオがあります。挑めるのは、一度に一つです。")); } if !can_start(&g.p, &s) { g.se("no"); return Go::Push(Msg::one(if g.p.rank < MIN_RANK { "シナリオに挑めるのは、C級になってからです。".to_string() } else if g.p.town[GUILD] < guild_lv(s.stars) { format!("これに挑めるのは、ギルドがLv{}からです。\nギルドを支援してみましょう。", guild_lv(s.stars)) } else { "まだ発動の条件を満たしていません。".to_string() })); }
                g.se("ok"); g.tale = s.id.clone(); let q = format!("「{}」に挑みますか？\n推奨は{}級です。{}", s.title, RANK[s.rec], if g.p.rank < s.rec { "いまの級では手ごわいでしょう。" } else { "" }); Go::Push(Ask::new(q, vec!["まだ やめておく", "挑む"], |g, a| { if a != 1 { return Go::Pop; } let Some(s) = g.lib.iter().find(|e| e.s.id == g.tale).map(|e| e.s.clone()) else { return Go::Pop }; start(&mut g.p, &s); g.se("rank"); g.save(); let mut m = Msg::new(s.intro.clone()); m.then = Some(Box::new(Story::new(true))); Go::To(m) })) }
            _ => Go::Stay }
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        f.master(); f.clear(0); f.shade(0, 0, 640, 400, 5); let p = &g.p; let n = g.lib.len(); f.win(4, 4, 266, 392); f.title(16, 6, "シナリオの掲示板");
        let mut v: Vec<Row> = g.lib.iter().map(|e| { let on = p.ex.0.run.as_ref().is_some_and(|r| r.s.0.id == e.s.id); let ok = can_start(p, &e.s); let r = Row::new(&e.s.title).off(!ok).mark(on); match medal(p, &e.s.id) { _ if on => r.r("挑戦中"), Some(m) => r.r(format!("{}章", GRADE[m.grade as usize])), None if ok => r.r("NEW"), None => r.r("") } }).collect(); v.extend(Self::extra(g).into_iter().map(|s| Row::new(s).icon("tool")));
        list(f, g, 12, 32, 246, 15, &v, &self.c, true); let mut y = 316; if g.can_open { y = para12(f, 16, y, 40, "ファイルを窓に落としても追加できます。", 2); } if !g.bad.is_empty() { para12(f, 16, y + 2, 40, &format!("読めないファイル {}個: {}", g.bad.len(), g.bad[0]), 6); }
        f.win(274, 4, 362, 392); let x = 290; let Some(e) = g.lib.get(self.c.i) else { para(f, x, 24, 41, if self.c.i == n && g.can_pick { "もらったシナリオのファイル(.slsc)をえらんで、この掲示板に加えます。" } else { "シナリオのファイルを入れておく場所をひらきます。ここに置けば、もどってきたときに読みこみます。" }, 4); return };
        let s = &e.s; let m = medal(p, &s.id); badge(f, 572, 16, 1, &s.badge, m.map_or(0, |m| m.grade), g.t); f.text(x, 18, &s.title, 8); f.text12(x, 40, &format!("作者 {}  版{}", s.author, s.ver), 2); f.text(x, 58, &format!("難易度 {}", stars(s.stars)), 4); f.text(x, 78, &format!("推奨ランク {}級   目安 {}日", RANK[s.rec], s.par), if p.rank < s.rec { 6 } else { 4 });
        f.rect(x, 100, 330, 1, 2); f.title(x, 106, "ゴール"); let q = &s.steps[s.goal()]; f.text(x + 72, 107, &q.name, 8); let y = para(f, x, 130, 41, &q.goal_text(), 4) + 2;
        // 条件の行: (文, 済んだか, 数えるか, その条件ぜんたいが済んだか)
        let gl = guild_lv(s.stars); let mut rows: Vec<(String, bool, usize, bool)> = [(format!("{}級以上", RANK[MIN_RANK]), p.rank >= MIN_RANK), (format!("ギルドのLv{}以上(いま Lv{})", gl, p.town[GUILD]), p.town[GUILD] >= gl)].into_iter().map(|(t, ok)| (t, ok, 1, ok)).collect();
        for c in &s.needs { if c.of.len() == 1 && (c.of[0].kind == C_RANK && c.of[0].a <= MIN_RANK as i32 || c.of[0].kind == C_TOWN && c.of[0].a == GUILD as i32 && c.of[0].b <= gl as i32) { continue; }
            let ok = need(p, None, c); let part = c.n as usize != c.of.len(); if part { rows.push((format!("次のうち{}つ", c.n), ok, 0, ok)); }
            for c in &c.of {
                // まだ見ていない結末の名前は伏せる。長いものは枠に合わせて切る
                let mut t = if c.kind == C_ENDING && !met(p, None, c) { format!("「{}」で、ある結末を見る", c.ending().1) } else { s.cond_text(c) }; if tw(&t) > 48 * 8 { while tw(&t) > 46 * 8 { t.pop(); } t.push('…'); }
                rows.push((if part { format!("  {}", t) } else { t }, met(p, None, c), 1, ok)); } }
        // 条件が入りきらないときは、まずゴールの文を2行までにし、それでも余れば「ほか◯件」にまとめる
        let mut text = wrap(&q.text, 54); let room = |l: usize| ((300 - y - l as i32 * 14) / 15).max(1) as usize; if rows.len() > room(text.len()) && text.len() > 2 { text.truncate(2); text[1].push('…'); }
        let n = room(text.len()); if rows.len() > n { let rest = rows.split_off(n - 1); let ok = rest.iter().all(|r| r.3); rows.push((format!("ほか{}件", rest.iter().map(|r| r.2).sum::<usize>()), ok, 0, ok)); }
        let mut y = y; for l in &text { f.text12(x, y, l.trim_start(), 2); y += 14; } y += 6; f.title(x, y, "発動の条件"); y += 22;
        for (t, ok, ..) in &rows { f.text12(x + 2, y, if *ok { "済" } else { "未" }, if *ok { 10 } else { 6 }); f.text12(x + 24, y, t, if *ok { 4 } else { 2 }); y += 15; }
        f.rect(x, 330, 330, 1, 2); f.text12(x, 338, &format!("勲章の称号 「{}」 {}", s.award.name, s.award.text()), 7); match m { Some(m) => { f.text12(x, 354, &format!("{}章  クリア{}回  最短{}日  結末 {}/{}", GRADE[m.grade as usize], m.times, m.best, m.ends.len(), m.all_ends), 8); } None => { f.text12(x, 354, "まだ クリアしていません", 2); } } f.text12(x, 374, if e.preset { "X:挑む  Z:もどる" } else { "X:挑む  Z:もどる  A:取りのぞく" }, 2);
    }
}

// ---- 進み具合 ----
/// guild: ギルドにいる(渡す・えらぶ・報告ができる)
pub struct Story { guild: bool, c: Cur }
impl Story { pub fn new(guild: bool) -> Self { Story { guild, c: Cur::default() } }
    /// ゴールをいちばん上に、終わったものは下に並べる
    fn order(r: &Run) -> Vec<usize> { let mut v: Vec<usize> = (0..r.done.len()).filter(|i| r.view(*i) != View::Hidden).collect(); v.sort_by_key(|i| (!r.s.0.steps[*i].goal, match r.view(*i) { View::Open => 0, View::Hint => 1, _ => 2 })); v }
    fn ready(r: &Run, p: &Player, i: usize) -> bool { let q = &r.s.0.steps[i]; r.view(i) == View::Open && (q.task.kind == T_CHOICE || q.deliver() && r.have(p, i) >= q.task.n) } }
/// ギルドですることがあるか(印を付ける)
pub fn waiting(p: &Player) -> bool { p.ex.0.run.as_ref().is_some_and(|r| r.finished() || (0..r.done.len()).any(|i| Story::ready(r, p, i))) }
impl Scene for Story {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        let news = take_news(&mut g.p); if !news.is_empty() { g.se("quest"); if self.guild { g.save(); } return Go::Push(Msg::new(news)); }
        let Some(r) = &g.p.ex.0.run else { return Go::Pop }; if self.guild && r.finished() { return Go::To(Box::new(Gala::new(g))); }
        let v = Self::order(r); let n = v.len() + self.guild as usize; if i.on.menu && !self.guild { g.se("cancel"); return Go::Pop; }
        match self.c.step(g, i, n, 15) { Pick::Back => Go::Pop, Pick::Ok(k) if k == v.len() => { g.se("ok"); Go::Push(Ask::new("このシナリオをやめますか？ 進み具合は消えます。あとで、はじめから挑めます。", vec!["つづける", "やめる"], |g, k| { if k == 1 { give_up(&mut g.p); g.save(); } Go::Pop })) }
            Pick::Ok(k) => { let k = v[k]; let r = g.p.ex.0.run.as_ref().unwrap(); if !self.guild || !Self::ready(r, &g.p, k) { g.se("no"); return Go::Stay; } let q = r.s.0.steps[k].clone(); g.se("ok"); if q.task.kind == T_CHOICE { return Go::Push(Box::new(Choice { i: k, c: Cur::default() })); }
                g.tmp = k; let s = if let Some(j) = (q.task.kind == T_GEAR).then(|| pick_gear(&g.p, &q.task)).flatten() { format!("荷物の中の「{}」をわたしますか？\n(はめてある核は もどってきます)", g.p.bag[j].name()) } else { format!("{}。わたしますか？", q.goal_text().replace("をおさめる", "")) }; Go::Push(Ask::new(s, vec!["わたす", "まだ持っておく"], |g, a| { if a == 0 { let k = g.tmp; hand_in(&mut g.p, k); } Go::Pop })) }
            _ => Go::Stay }
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        f.master(); f.clear(0); f.shade(0, 0, 640, 400, 11); let p = &g.p; let Some(r) = &p.ex.0.run else { return }; let s = &r.s.0; let v = Self::order(r); let goal = s.goal(); let days = r.days(p);
        f.win(4, 4, 632, 72); f.title(16, 6, &s.title); f.text12(420, 12, &format!("難易度{}  {}日目 / 目安{}日", stars(s.stars), days, s.par), if days <= s.par { 4 } else { 6 }); f.text(20, 32, "ゴール", 8); let gt = s.steps[goal].goal_text().replace('\n', " "); if tw(&gt) > 540 { f.text12(80, 34, &gt, 4); } else { f.text(80, 32, &gt, 4); }
        let (a, b) = r.toward(p); if r.finished() { f.text(80, 52, "達成！ ギルドで報告しよう", 10); } else if r.open[goal] { f.text(80, 52, "道はひらけた。あとは やりとげるだけ！", 10); } else { f.text12(80, 54, &format!("ゴールへの道 {}/{}", a, b), 4); f.bar(190, 54, 300, 11, a as i32, b as i32, 8); }
        f.win(4, 80, 262, 316); let mut rows: Vec<Row> = v.iter().map(|i| { let q = &s.steps[*i]; let row = Row::new(if r.view(*i) == View::Hint && !q.goal { "？？？" } else { q.name.as_str() }).icon(if q.goal { "gem" } else if q.extra { "coin" } else { "quest" }); match r.view(*i) { View::Done => row.r("済").off(true), View::Hint => row.off(!q.goal), _ => { let n = q.task.n; let h = r.have(p, *i); let ok = Self::ready(r, p, *i); row.r(if q.task.kind == T_CHOICE { "えらぶ".into() } else if ok { "わたせる".into() } else if n > 1 { format!("{}/{}", h.min(n), n) } else { String::new() }).mark(ok) } } }).collect(); if self.guild { rows.push(Row::new("このシナリオをやめる").off(true)); }
        list(f, g, 12, 92, 242, 15, &rows, &self.c, true); f.spr("coin", 14, 372); f.text12(34, 375, "おまけ(勲章の格が上がる)", 2);
        f.win(270, 80, 366, 316); let x = 286; let Some(i) = v.get(self.c.i) else { return }; let q = &s.steps[*i]; let view = r.view(*i);
        if view == View::Hint && !q.goal { f.text(x, 96, "？？？", 8); f.text12(x, 120, "まだ くわしいことは わからない。", 2); para(f, x, 146, 41, &q.hint, 4); return; }
        f.text(x, 96, &q.name, 8); if !q.client.is_empty() { f.text12(x, 116, &format!("依頼主 {}", q.client), 2); } let mut y = para(f, x, 136, 41, &q.text, 4) + 6; f.title(x, y, "目的"); y = para(f, x, y + 23, 41, &q.goal_text(), 8);
        if view == View::Open && q.task.n > 1 { f.text(x, y, &format!("いま {}/{}", r.have(p, *i).min(q.task.n), q.task.n), 4); y += 20; } if view == View::Hint && !q.hint.is_empty() { y = para(f, x, y + 4, 41, &q.hint, 15); } if view == View::Done { f.text(x, y, "なしとげた！", 10); if r.choice[*i] > 0 { para12(f, x, y + 20, 54, &format!("えらんだこと：{}", q.opts[r.choice[*i] as usize - 1].0), 4); } }
        let first = medal(p, &s.id).is_none(); let rw = if first { q.reward_text() } else { q.reward.iter().filter(|r| r.kind == R_GOLD).map(|r| format!("{}G", (r.n / 2).max(1))).collect::<Vec<_>>().join("") }; if !rw.is_empty() { para12(f, x, 344, 54, &format!("ほうび {}", rw), 7); }
        f.text12(x, 378, if self.guild { if Self::ready(r, p, *i) { "X:すすめる  Z:もどる" } else { "Z:もどる" } } else if Self::ready(r, p, *i) { "これは ギルドで すすめられる  Z:もどる" } else { "Z:もどる" }, 2);
    }
}
struct Choice { i: usize, c: Cur }
impl Scene for Choice {
    fn overlay(&self) -> bool { true }
    fn tick(&mut self, g: &mut G, i: &Input) -> Go { let n = g.p.ex.0.run.as_ref().map_or(0, |r| r.s.0.steps[self.i].opts.len()); match self.c.step(g, i, n, 4) { Pick::Back => Go::Pop, Pick::Ok(k) => { g.se("rank"); choose(&mut g.p, self.i, k); Go::Pop } _ => Go::Stay } }
    fn draw(&self, g: &G, f: &mut Frame) { let Some(r) = &g.p.ex.0.run else { return }; let q = &r.s.0.steps[self.i]; let l = wrap(&q.text, 46); let h = 74 + 20 * l.len() as i32 + RH * q.opts.len() as i32; let y = 190 - h / 2; f.win(110, y, 420, h); f.title(126, y - 6, &q.name); for (k, s) in l.iter().enumerate() { f.text(128, y + 18 + 20 * k as i32, s.trim_start(), 4); } let v: Vec<Row> = q.opts.iter().map(|o| Row::new(&o.0)).collect(); let y2 = y + 28 + 20 * l.len() as i32; list(f, g, 126, y2, 388, 4, &v, &self.c, true); f.text12(128, y2 + RH * q.opts.len() as i32 + 12, "えらびなおしは できません。よく考えて。  Z:まだ決めない", 2); }
}

// ---- 結びと授与 ----
pub struct Gala { m: usize, end: (String, Vec<String>), new: bool, up: bool, i: usize, t: i32 }
impl Gala { pub fn new(g: &mut G) -> Self {
    let (m, end, new, up) = finish(&mut g.p).unwrap_or_default(); if new { g.p.ex.0.wear = m + 1; } g.p.clamp(); g.save(); Gala { m, end, new, up, i: 0, t: 0 } } }
impl Scene for Gala {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go { g.song = "ending"; self.t += 1; if self.i == self.end.1.len() && self.t == 30 { g.se("rank"); } if i.on.ok && self.t > if self.i == self.end.1.len() { 60 } else { 20 } { self.i += 1; self.t = 0; g.se("cursor"); if self.i > self.end.1.len() { let v = titles_pages(g); g.save(); return if v.is_empty() { Go::Pop } else { Go::To(Msg::new(v)) }; } } Go::Stay }
    fn draw(&self, g: &G, f: &mut Frame) {
        f.master(); f.clear(1); let t = g.t; for k in 0..70 { let (x, y) = ((k * 131) % 640, (k * 71 + t as i32 / 6) % 400); if (t as i32 / 20 + k) % 7 > 0 { f.set(x, y, if k % 4 == 0 { 8 } else { 12 }); } } let Some(m) = g.p.ex.0.medals.get(self.m) else { return };
        if let Some(s) = self.end.1.get(self.i) { f.text_c(320, 60, &m.title, 8); f.text_c(320, 86, &format!("― {} ―", self.end.0), 4); let l = wrap(s, 52); let mut y = 210 - l.len() as i32 * 12; for l in l { let l = l.trim_start(); f.text_c(320, y, l, 4); y += 24; } if self.t > 20 && t / 20 % 2 == 0 { f.text_c(320, 366, "▼", 8); } return; }
        // 勲章が上から降りてきて、止まる
        let y = if self.t < 30 { 84 - (30 - self.t) * (30 - self.t) / 5 } else { 84 }; if self.t >= 30 { for k in 0..12 { let a = (k * 30 + t as i32 / 2) % 360; let (dx, dy) = ray(a); for r in (80..200).step_by(5) { let w = r / 40; let y = 156 + dy * r / 100; if !(44..254).contains(&y) { continue; } f.rect(320 + dx * r / 100, y, w, w, if (r / 5 + k) % 2 == 0 { 8 } else { 5 }); } } }
        badge(f, 248, y, 3, &m.badge, m.grade, t); if self.t < 30 { return; } glitter(f, 230, 70, 180, 180, t, 7); f.text_c(320, 24, if self.new { "シナリオクリア！" } else { "ふたたび クリア！" }, 8);
        f.text_c(320, 262, &format!("「{}」の勲章({})", m.title, GRADE[m.grade as usize]), 4); f.text_c(320, 288, if self.new { "勲章を さずかった！" } else if self.up { "勲章の格が 上がった！" } else { "またひとつ、思い出がふえた。" }, 8);
        if self.new { f.text_c(320, 314, &format!("称号「{}」 {}", m.award.name, m.award.text()), 7); } if m.grade < 3 { f.text12(320 - 150, 340, "おまけを全部すませると格が上がり、目安の日数以内なら さらに上がる。", 2); } if t / 20 % 2 == 0 { f.text_c(320, 370, "▼", 8); }
    }
}
/// 角度(度)の向きを100倍で。12方向ぶんの表を補間する
fn ray(a: i32) -> (i32, i32) { const C: [i32; 13] = [100, 87, 50, 0, -50, -87, -100, -87, -50, 0, 50, 87, 100]; let g = |a: i32| { let a = a.rem_euclid(360); let (k, m) = ((a / 30) as usize, a % 30); (C[k] * (30 - m) + C[k + 1] * m) / 30 }; (g(a), g(a - 90)) }

// ---- 飾り棚 ----
const COLS: usize = 7; const ROWS: usize = 3;
/// 棚の絵。手帳のページと全画面の両方で使う
pub fn shelf(f: &mut Frame, g: &G, x: i32, y: i32, cols: usize, rows: usize, top: usize, sel: Option<usize>) {
    let ms = &g.p.ex.0.medals; let rest: Vec<&Entry> = g.lib.iter().filter(|e| medal(&g.p, &e.s.id).is_none()).collect();
    for r in 0..rows { let yy = y + r as i32 * 76; f.rect(x, yy, cols as i32 * 72, 66, 5); f.shade(x, yy, cols as i32 * 72, 66, 0); f.rect(x - 4, yy + 66, cols as i32 * 72 + 8, 3, 15); f.rect(x - 4, yy + 69, cols as i32 * 72 + 8, 5, 14); f.rect(x - 4, yy + 74, cols as i32 * 72 + 8, 1, 0);
        for c in 0..cols { let k = top + r * cols + c; let (bx, by) = (x + c as i32 * 72 + 12, yy + 14); if let Some(m) = ms.get(k) { badge(f, bx, by, 1, &m.badge, m.grade, g.t + k as u32 * 34); } else if let Some(e) = rest.get(k - ms.len()) { badge(f, bx, by, 1, &e.s.badge, 0, 0); } if sel == Some(k) { f.frame(bx - 6, by - 8, 60, 60, 8); if g.t / 16 % 2 == 0 { f.frame(bx - 7, by - 9, 62, 62, 4); } } } }
}
pub struct Shelf { i: usize, top: usize }
impl Shelf { pub fn new() -> Self { Shelf { i: 0, top: 0 } } }
impl Scene for Shelf {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        let n = g.p.ex.0.medals.len(); let all = n + g.lib.iter().filter(|e| medal(&g.p, &e.s.id).is_none()).count(); if i.on.cancel || i.on.menu { g.se("cancel"); return Go::Pop; } if all == 0 { return Go::Stay; }
        let o = self.i; if i.on.left { self.i = (self.i + all - 1) % all; } if i.on.right { self.i = (self.i + 1) % all; } if i.on.up && self.i >= COLS { self.i -= COLS; } if i.on.down && self.i + COLS < all { self.i += COLS; } if o != self.i { g.se("cursor"); } let r = self.i / COLS; if r < self.top { self.top = r; } if r >= self.top + ROWS { self.top = r + 1 - ROWS; }
        if i.on.ok { if self.i < n { g.se("ok"); return Go::Push(Box::new(Zoom { i: self.i, page: 0 })); } g.se("no"); } Go::Stay
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        f.master(); f.clear(0); f.win(4, 4, 632, 392); let ms = &g.p.ex.0.medals; let c = |k| ms.iter().filter(|m| m.grade == k).count(); f.title(16, 8, "勲章の飾り棚"); f.text_r(620, 12, &format!("{}個  金{} 銀{} 銅{}", ms.len(), c(3), c(2), c(1)), 8); shelf(f, g, 68, 40, COLS, ROWS, self.top * COLS, Some(self.i)); glitter(f, 68, 40, 504, 220, g.t, 5);
        let x = 40; match ms.get(self.i) { Some(m) => { f.text(x, 280, &m.title, 8); f.text(x + 300, 280, &stars(m.stars), 4); f.text(x, 302, &format!("{}章   称号「{}」 {}", GRADE[m.grade as usize], m.award.name, m.award.text()), 4); f.text12(x, 328, &format!("{}日目に授与  クリア{}回  最短{}日  見た結末 {}/{}", m.day, m.times, m.best, m.ends.len(), m.all_ends), 4); f.text12(x, 370, "X:手にとって眺める  Z:もどる", 2); }
            None => { f.text(x, 280, if g.lib.is_empty() && ms.is_empty() { "まだ 何も飾られていない。" } else { "まだ 手にしていない勲章" }, 2); f.text12(x, 306, "シナリオをクリアすると、ここに勲章が飾られます。C級になり、ギルドを支援すると挑めます。", 2); f.text12(x, 370, "Z:もどる", 2); } }
    }
}
/// 一つを手にとって眺める
struct Zoom { i: usize, page: usize }
impl Scene for Zoom {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        let n = g.p.ex.0.medals.len(); if i.on.cancel || i.on.menu || n == 0 { g.se("cancel"); return Go::Pop; } let o = (self.i, self.page); if i.on.left { self.i = (self.i + n - 1) % n; self.page = 0; } if i.on.right { self.i = (self.i + 1) % n; self.page = 0; }
        let e: usize = g.p.ex.0.medals[self.i].ends.iter().map(|e| e.1.len()).sum(); if i.on.down { self.page = (self.page + 1) % (e + 1); } if i.on.up { self.page = (self.page + e) % (e + 1); } if o != (self.i, self.page) { g.se("cursor"); }
        if i.on.ok { let w = &mut g.p.ex.0.wear; *w = if *w == self.i + 1 { 0 } else { self.i + 1 }; g.p.clamp(); g.se("quest"); } Go::Stay
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        f.master(); f.clear(0); let Some(m) = g.p.ex.0.medals.get(self.i) else { return }; f.win(4, 4, 632, 392); f.rect(24, 40, 232, 232, 5); f.shade(24, 40, 232, 232, 0); f.frame(24, 40, 232, 232, 15); f.frame(27, 43, 226, 226, 14); badge(f, 44, 60, 4, &m.badge, m.grade, g.t); glitter(f, 34, 50, 212, 212, g.t, 6);
        f.title(16, 8, &m.title); f.text_r(620, 12, &format!("{}/{}", self.i + 1, g.p.ex.0.medals.len()), 2); let x = 276; f.text(x, 40, &format!("{}章", GRADE[m.grade as usize]), 8); f.text(x + 60, 40, &stars(m.stars), 4); let on = g.p.ex.0.wear == self.i + 1; f.text(x, 64, &format!("称号「{}」", m.award.name), 4); f.text(x, 84, &m.award.text(), 7); f.text12(x + 150, 88, if on { "いま名のっている" } else { "" }, 10);
        let l = [format!("授与 {}日目", m.day), format!("クリア {}回   最短 {}日", m.times, m.best), format!("見た結末 {}/{}", m.ends.len(), m.all_ends)]; for (k, s) in l.iter().enumerate() { f.text(x, 112 + k as i32 * 20, s, 4); }
        f.rect(x, 178, 344, 1, 2); let mut k = self.page; if k == 0 { f.text12(x, 188, "上下で、見た結末を読みかえせます。", 2); let mut y = 208; for e in &m.ends { f.text(x, y, &format!("「{}」", e.0), 8); y += 20; } for _ in m.ends.len()..m.all_ends { f.text(x, y, "「？？？」", 2); y += 20; } }
        else { k -= 1; for e in &m.ends { if k < e.1.len() { f.text(x, 188, &format!("― {} ―", e.0), 8); para(f, x, 212, 42, &e.1[k], 4); break; } k -= e.1.len(); } }
        f.text12(24, 376, &format!("左右:ほかの勲章  上下:結末を読む  X:{}  Z:もどる", if on { "ふだんの称号にもどす" } else { "この称号を名のる" }), 2);
    }
}
