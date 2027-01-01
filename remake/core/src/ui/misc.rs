//! 題名・記録選び・冒険者登録・レベルアップ・墓碑・結び
use super::*; use crate::{data::*, quest};
pub struct Title { c: Cur, mode: u8, seen: bool } // 0:題名 1:つづき 2:はじめから 3:消す
impl Title { pub fn new() -> Self { Title { c: Cur::default(), mode: 0, seen: false } } }
const COPYRIGHT: &str = "SlimeDungeon (c) 2026-2027 WildTree with Claude";
const TM: [&str; 5] = ["つづきから", "はじめから", "設定", "記録を消す", "おわる"];
impl Scene for Title {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        g.song = "title"; let any = g.saves.iter().any(|s| s.is_some());
        if self.mode == 0 { if !self.seen { self.seen = true; if !any { self.c.i = 1; } }
            if let Pick::Ok(k) = self.c.step(g, i, if g.web { 4 } else { 5 }, 5) { match k { 0 | 3 if !any => g.se("no"), 0 | 1 | 3 => { g.se("ok"); self.mode = [1, 2, 0, 3][k]; self.c = Cur::default(); } 2 => { g.se("ok"); return Go::Push(Box::new(menu::Opt::default())); } _ => g.out.push(Out::Quit) } } return Go::Stay; }
        match self.c.step(g, i, 3, 3) {
            Pick::Back => { let m = self.mode; self.mode = 0; self.c.i = [0, 0, 1, 3][m as usize]; }
            Pick::Ok(s) => { let some = g.saves[s].clone(); match (self.mode, some) {
                (1, Some(p)) => { g.se("ok"); g.p = p; g.slot = s; g.rng = Rng::new(g.p.seed ^ g.t); let broke = g.p.in_dive; let t = Box::new(town_ui::Town::new(g, 0)); if broke { town::come_home(&mut g.p); g.p.day += 1; quest::new_day(&mut g.p, &mut g.rng); g.save(); } return Go::Reset(t); }
                (2, None) => { g.se("ok"); g.slot = s; return Go::To(Box::new(Naming::new())); }
                (2, Some(_)) => { g.se("no"); return Go::Push(Msg::one("そこには すでに記録があります。空いている場所を選ぶか、「記録を消す」で消してください。")); }
                (3, Some(p)) => { g.se("ok"); g.slot = s; return Go::Push(Ask::new(format!("{}(Lv{})の記録を消しますか？ もとには戻せません。", p.name, p.lv), vec!["やめる", "消す"], |g, k| { if k == 1 { g.saves[g.slot] = None; g.out.push(Out::Delete(g.slot)); } Go::Pop })); }
                _ => g.se("no") } }
            _ => {} } Go::Stay
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        f.pic("title", 0, 0, true); f.text_o(132, 380, COPYRIGHT, 4);
        if self.mode == 0 { let n = if g.web { 4 } else { 5 }; let v: Vec<Row> = TM[..n].iter().enumerate().map(|(k, s)| Row::new(*s).off(matches!(k, 0 | 3) && !g.saves.iter().any(|s| s.is_some()))).collect(); f.win(246, 240, 148, 16 + 18 * n as i32); list(f, g, 256, 249, 128, 5, &v, &self.c, true); f.text_o(224, 354, "Zキー:もどる  Xキー:決定", 4); }
        else { f.win(150, 252, 340, 124); f.title(166, 244, ["", "どの記録で続けますか", "どこに記録しますか", "どの記録を消しますか"][self.mode as usize]); for k in 0..3 { let y = 268 + k * 34; if self.c.i == k as usize { f.rect(162, y, 316, 32, 6); } match &g.saves[k as usize] { None => { f.text(174, y + 8, &format!("{}  ── 空き ──", k + 1), if self.c.i == k as usize { 4 } else { 2 }); } Some(p) => { f.text(174, y, &format!("{} {}", k + 1, p.name), 4); f.text_r(470, y, &format!("Lv{} {}級", p.lv, RANK[p.rank]), 8); f.text12(190, y + 18, &format!("{}日目  冒険{}回  {}G{}", p.day, p.dives, p.gold, if p.hard { "  いちどきり" } else { "" }), 4); } } } }
    }
}
const KANA: [&str; 3] = ["あいうえおはひふへほかきくけこまみむめもさしすせそや ゆ よたちつてとらりるれろなにぬねのわをん！？がぎぐげごばびぶべぼざじずぜぞぱぴぷぺぽだぢづでどっゃゅょーぁぃぅぇぉ・☆♪★ ", "アイウエオハヒフヘホカキクケコマミムメモサシスセソヤ ユ ヨタチツテトラリルレロナニヌネノワヲン！？ガギグゲゴバビブベボザジズゼゾパピプペポダヂヅデドッャュョーァィゥェォ・☆♪★ヴ", "ABCDEabcdeFGHIJfghijKLMNOklmnoPQRSTpqrstUVWXYuvwxyZ0123z456789   -.'                                 "];
const NAMES: [[&str; 5]; 2] = [["アルト", "レオン", "カイ", "ハルト", "ノア"], ["リーナ", "ミント", "ソフィ", "ユズ", "エマ"]];
/// 名前の最大文字数。全角で8文字(128ドット)まで各画面に収まる
pub const NAME_MAX: usize = 8;
pub struct Naming { step: u8, girl: bool, hard: bool, name: Vec<char>, page: usize, x: i32, y: i32, c: Cur }
impl Naming { pub fn new() -> Self { Naming { step: 0, girl: false, hard: false, name: vec![], page: 0, x: 0, y: 0, c: Cur::default() } }
    fn ch(&self) -> char { if self.y > 9 { return '決'; } KANA[self.page].chars().nth((self.y * 10 + self.x) as usize).unwrap_or(' ') }
    /// カーソルを動かす。空白のますは飛ばし、いちばん下の段(y=10)では項目ごとに動く
    fn mv(&mut self, dx: i32, dy: i32) {
        if dx != 0 { if self.y == 10 { let k = NAME_COL.iter().rposition(|&c| c <= self.x).unwrap_or(0) as i32; self.x = NAME_COL[((k + dx + 4) % 4) as usize]; } else { loop { self.x = (self.x + dx + 10) % 10; if self.ch() != ' ' { break; } } } }
        if dy != 0 { loop { self.y = (self.y + dy + 11) % 11; if self.ch() != ' ' { break; } } }
    }
    fn turn(&mut self) { self.page = (self.page + 1) % 3; while self.ch() == ' ' { self.y -= 1; } }
}
/// いちばん下の段の項目(文字種・おまかせ・消す・決定)が始まる列
const NAME_COL: [i32; 4] = [0, 3, 6, 8];
impl Scene for Naming {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        g.song = "town";
        match self.step {
            0 => match self.c.step(g, i, 2, 2) { Pick::Ok(k) => { g.se("ok"); self.girl = k == 1; self.name = g.rng.pick(&NAMES[k]).chars().collect(); self.step = 1; } Pick::Back => return Go::To(Box::new(Title::new())), _ => {} },
            1 => { let o = (self.x, self.y); if i.on.left { self.mv(-1, 0); } if i.on.right { self.mv(1, 0); } if i.on.up { self.mv(0, -1); } if i.on.down { self.mv(0, 1); } if o != (self.x, self.y) { g.se("cursor"); }
                if i.on.cancel { g.se("cancel"); if self.name.pop().is_none() { self.step = 0; } } if i.on.sub { self.turn(); g.se("ok"); }
                if i.on.menu { self.y = 10; self.x = 9; }
                if i.on.ok { if self.y < 10 { let ch = self.ch(); if ch != ' ' && self.name.len() < NAME_MAX { self.name.push(ch); g.se("ok"); } else { g.se("no"); } }
                    else { match self.x { 0..=2 => { self.turn(); g.se("ok"); } 3..=5 => { self.name = g.rng.pick(&NAMES[self.girl as usize]).chars().collect(); g.se("ok"); } 6..=7 => { self.name.pop(); g.se("cancel"); } _ => if self.name.is_empty() { g.se("no") } else { g.se("ok"); self.step = 2; self.c = Cur::default(); } } } } }
            _ => match self.c.step(g, i, 2, 2) { Pick::Back => self.step = 1, Pick::Ok(k) => { self.hard = k == 1; g.se("rank"); let n: String = self.name.iter().collect(); let s = g.rng.next(); g.p = Player::new(&n, self.girl, self.hard, s); quest::new_day(&mut g.p, &mut g.rng); g.p.omens = [0; N_DUNGEONS];
                let t = Box::new(town_ui::Town::new(g, 0)); g.save(); let m = Msg::new(vec![format!("ようこそ、{}さん。冒険者ギルドへ！", g.p.name), "この町のまわりのダンジョンには、なぜかスライムしかいません。魔王も、さらわれた姫も、とくにいません。".to_string(), "気が向いたら依頼を受けて、もぐって、帰って、眠る。それが ここの冒険者の暮らしです。".to_string(), "まずは雑貨店で武器を買ってみてください。お守りにはヒールの核をはめておきました。それでは、よい一日を！".to_string()]); let mut m = m; m.then = None; return Go::To(Box::new(Two(Some(t), Some(m)))); } _ => {} },
        } Go::Stay
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        f.pic("guild", 0, 0, true); f.shade(0, 0, 640, 400, 0); f.rect(400, 0, 240, 400, 0); f.shade(400, 0, 240, 400, 1);
        f.win(60, 30, 520, 50); f.title(76, 22, "冒険者登録"); f.text(90, 50, "名前", 8); let mut x = 140; for k in 0..NAME_MAX { f.rect(x, 68, 18, 2, 2); if let Some(c) = self.name.get(k) { let mut b = [0; 4]; f.text(x, 50, c.encode_utf8(&mut b), 4); } x += 22; } f.text(340, 50, if self.step == 0 { "" } else if self.girl { "女性" } else { "男性" }, 4);
        match self.step {
            0 => { f.win(180, 120, 280, 120); f.text(204, 136, "性別を選んでください。", 4); f.text12(204, 156, "(能力に差はありません)", 2); list(f, g, 204, 178, 160, 2, &[Row::new("男性"), Row::new("女性")], &self.c, true); f.rect(390, 178, 48, 48, 0); f.spr(if self.c.i == 0 { "hero0_0_0" } else { "hero1_0_0" }, 402, 190); }
            1 => { f.win(130, 96, 380, 292); for y in 0..10 { for x in 0..10 { let c = KANA[self.page].chars().nth((y * 10 + x) as usize).unwrap_or(' '); let (px, py) = (152 + x * 32 + if x >= 5 { 14 } else { 0 }, 110 + y * 24); if self.x == x && self.y == y { f.rect(px - 5, py - 3, 26, 22, 6); } let mut b = [0; 4]; f.text(px, py, c.encode_utf8(&mut b), 4); } }
                for (k, (s, a, b)) in [("かな/カナ/英", 0, 2), ("おまかせ", 3, 5), ("消す", 6, 7), ("決定", 8, 9)].iter().enumerate() { let x = [146, 268, 356, 420][k]; if self.y == 10 && (*a..=*b).contains(&self.x) { f.rect(x - 4, 354, tw(s) + 8, 20, 6); } f.text(x, 356, s, 8); } }
            _ => { f.win(110, 110, 420, 170); f.text(130, 124, "どんなふうに暮らしますか？", 4); list(f, g, 130, 150, 380, 2, &[Row::new("のんびり"), Row::new("いちどきり")], &self.c, true); para(f, 130, 200, 46, if self.c.i == 0 { "たおれても 救助隊が町へ運んでくれます。お金の1割と、身についていない経験の半分を失います。" } else { "たおれたら そこでおしまい。記録も消えます。覚悟のある冒険者向けです。" }, 8); }
        }
    }
}
/// 下の画面を出してから、その上に重ねる
pub struct Two(pub Option<Box<dyn Scene>>, pub Option<Box<Msg>>);
impl Scene for Two {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go { if let Some(m) = &mut self.1 { if let Go::Pop = m.tick(g, i) { self.1 = None; } return Go::Stay; } match self.0.take() { Some(s) => Go::Reset(s), None => Go::Pop } }
    fn draw(&self, g: &G, f: &mut Frame) { if let Some(s) = &self.0 { s.draw(g, f); } if let Some(m) = &self.1 { m.draw(g, f); } }
}

pub struct LevelUp { ch: Vec<u8>, c: Cur }
impl LevelUp { pub fn new(g: &mut G) -> Self { g.se("level"); let ch = g.p.level_choices(&mut g.rng); LevelUp { ch, c: Cur::default() } } }
fn card(k: u8) -> (&'static str, &'static str) { if k >= 100 { PERK[k as usize - 100] } else { CARD[k as usize] } }
impl Scene for LevelUp {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        let n = self.ch.len(); let o = self.c.i; if i.on.left { self.c.i = (self.c.i + n - 1) % n; } if i.on.right { self.c.i = (self.c.i + 1) % n; } if o != self.c.i { g.se("cursor"); }
        if i.on.ok { g.p.level_up(self.ch[self.c.i]); if g.p.pending_lv > 0 { *self = LevelUp::new(g); } else { g.se("quest"); g.save(); return Go::Pop; } } Go::Stay
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        f.master(); f.clear(1); for k in 0..40 { let (x, y) = ((k * 97 + g.t as i32 / 3) % 640, (k * 53 + g.t as i32 / 2) % 400); f.rect(x, y, 2, 2, if k % 3 == 0 { 8 } else { 11 }); }
        f.text_c(320, 24, &format!("レベルアップ！  Lv{} → {}", g.p.lv, g.p.lv + 1), 8); f.text_c(320, 50, if self.ch[0] >= 100 { "五つごとの節目。身につける「特性」をひとつ選んでください。" } else { "眠っている間に経験が身についた。伸ばす力をひとつ選んでください。" }, 4);
        for (k, c) in self.ch.iter().enumerate() { let x = 50 + k as i32 * 185; let on = k == self.c.i; let y = if on { 92 } else { 100 }; f.win(x, y, 170, 200); if on { f.frame(x - 2, y - 2, 174, 204, 8); } let (n, d) = card(*c); f.rect(x + 45, y + 24, 80, 64, 0); f.frame(x + 45, y + 24, 80, 64, 2);
            let ic = if *c >= 100 { "charm" } else { ["sword", "dagger", "spear", "staff", "armor", "gem"][*c as usize] }; f.spr(ic, x + 77, y + 48); f.text_c(x + 85, y + 102, n, 8); let mut yy = y + 130; for l in wrap(d, 18) { f.text_c(x + 85, yy, l.trim(), 4); yy += 18; } }
        f.text_c(320, 330, "左右で選んで Xキーで決定", 2); f.text_c(320, 356, &format!("力{} 技{} 速さ{} 知恵{}  基本HP{} 基本MP{}", g.p.st, g.p.te, g.p.sp, g.p.wi, g.p.base_hp, g.p.base_mp), 4);
    }
}
pub struct Rip { t: i32 }
impl Rip { pub fn new() -> Self { Rip { t: 0 } } }
impl Scene for Rip {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go { g.song = "requiem"; self.t += 1; if self.t == 1 { g.saves[g.slot] = None; g.out.push(Out::Delete(g.slot)); } if self.t > 60 && i.on.ok { g.dive = None; return Go::Reset(Box::new(Title::new())); } Go::Stay }
    fn draw(&self, g: &G, f: &mut Frame) { let p = &g.p; f.pic("rip", 0, 0, true); f.text_c(323, 215, &p.name, 4); f.win(40, 330, 560, 60); f.text(60, 342, &format!("Lv{}  {}級冒険者  {}日を生きた", p.lv, RANK[p.rank], p.day), 4); f.text(60, 362, &format!("スライム{}匹  依頼{}件  冒険{}回", p.total_kills(), p.quest_done, p.dives), 8); }
}
pub struct Ending { i: usize, t: i32, last: bool }
impl Ending { pub fn new(last: bool) -> Self { Ending { i: 0, t: 0, last } } }
const END1: [&str; 7] = ["スライムキングは 大きなあくびをした。", "「やれやれ、いい運動になった。\n　そなた、なかなか やるのう」", "べつに世界は救われなかった。\nもともと、危なくもなかったからだ。", "それでも町の人たちは 広場に机をならべ、\n一晩だけの ささやかな宴をひらいてくれた。", "ギルドの受付嬢が、そっと教えてくれた。\n「王さまの寝所の下に、もっと深い穴があるんです」", "あしたも 依頼は貼り出される。\n薬草は生え、スライムは はねる。", "スライムダンジョン\n\nあそんでくれて ありがとう"];
const END2: [&str; 6] = ["しずくは 目を閉じたまま、ほほえんだ。", "最初のスライムは、たった一滴の雨だったという。\nさびしくて、ふたつに分かれたのだと。", "赤いの、青いの、かたいの、眠いの。\nみんな、そのひとしずくの つづきだった。", "あなたは 空になった小びんに 泉の水をくみ、\n来た道を ゆっくり のぼっていった。", "町では パンの焼けるにおいがして、\nギルドの扉は きょうも開いていた。", "スライムダンジョン ─ はじまりのしずく ─\n\n冒険は まだ つづいてもいい"];
impl Scene for Ending {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go { g.song = "ending"; self.t += 1; let n = if self.last { END2.len() } else { END1.len() }; if i.on.ok && self.t > 40 { self.i += 1; self.t = 0; if self.i >= n { g.p.cleared = true; let v = titles_pages(g); let h = home(g); g.save(); return if v.is_empty() { Go::Reset(h) } else { Go::Reset(Box::new(Two(Some(h), Some(Msg::new(v))))) }; } } Go::Stay }
    fn draw(&self, g: &G, f: &mut Frame) { f.env(DUNGEON[6].env); f.clear(0); for k in 0..60 { let (x, y) = ((k * 131) % 640, (k * 71) % 260); if (g.t as i32 / 20 + k) % 7 > 0 { f.set(x, y, if k % 4 == 0 { 8 } else { 4 }); } } let sq = (g.t / 24 % 2) as i32 * 3; f.spr_ex(if self.last { "boss7" } else { "boss6" }, 232, 70, None, sq); for k in 0..5 { let n = ["m00_", "m01_", "m02_", "m06_", "m12_"][k as usize]; f.spr(&format!("{}{}", n, (g.t / 20 + k as u32) % 2), 120 + k * 94, 222); } let s = if self.last { END2[self.i] } else { END1[self.i] }; let mut y = 282; for l in s.split('\n') { f.text_c(320, y, l, 4); y += 24; } if self.t > 40 && g.t / 20 % 2 == 0 { f.text_c(320, 376, "▼", 8); } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn 名前入力のカーソルは空白に乗らない() {
        for page in 0..3 { for y in 0..11 { for x in 0..10 { for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let mut n = Naming { page, x, y, ..Naming::new() }; if n.ch() == ' ' { continue; } n.mv(dx, dy); assert!(n.ch() != ' ', "{page} {x} {y} {dx} {dy}"); n.turn(); assert!(n.ch() != ' ' && n.y >= 0); } } } }
        let mut n = Naming { y: 10, x: 1, ..Naming::new() }; let mut v = vec![]; for _ in 0..4 { n.mv(1, 0); v.push(n.x); } for _ in 0..4 { n.mv(-1, 0); v.push(n.x); } assert_eq!(v, [3, 6, 8, 0, 8, 6, 3, 0]);
        let mut n = Naming { page: 2, x: 9, y: 5, ..Naming::new() }; n.mv(0, 1); assert_eq!((n.x, n.y), (9, 10)); n.mv(0, -1); assert_eq!((n.x, n.y), (9, 5));
    }
}
