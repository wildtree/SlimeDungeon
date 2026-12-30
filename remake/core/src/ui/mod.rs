//! 画面の積み重ね(シーン)と入力。機種の層は Game::tick と Game::draw だけを呼ぶ。
use crate::{dungeon::Dive, gfx::*, player::Player, rng::Rng, save, scenario, town};
use alloc::{boxed::Box, format, string::{String, ToString}, vec, vec::Vec};
mod battle; mod field; mod menu; mod misc; mod story; mod town_ui;

/// 押されているボタン
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Keys { pub up: bool, pub down: bool, pub left: bool, pub right: bool, pub ok: bool, pub cancel: bool, pub menu: bool, pub sub: bool }
/// 押した瞬間(方向は自動連射つき)と、押しっぱなし
#[derive(Clone, Copy, Default)]
pub struct Input { pub on: Keys, pub held: Keys }
#[derive(Debug, PartialEq)]
pub enum Out { Se(&'static str), Save(usize, Vec<u8>), Delete(usize), Quit,
    /// シナリオの置き場所に書く(名前, 中身)・消す / ファイルを選んでもらって Game::import へ渡す / 置き場所をひらいて見せる
    KeepScenario(String, Vec<u8>), DropScenario(String), PickScenario, OpenFolder }
crate::bin_struct!(Options { speed: u8, bgm: u8, se: u8, full: bool, scale: u8 });
impl Default for Options { fn default() -> Self { Options { speed: 1, bgm: 7, se: 8, full: false, scale: 2 } } }
pub const OPT_SLOT: usize = 3;

pub struct G { pub p: Player, pub rng: Rng, pub dive: Option<Dive>, pub out: Vec<Out>, pub song: &'static str, pub t: u32, pub opt: Options, pub slot: usize, pub saves: [Option<Player>; 3], pub fade: i32, pub tmp: usize, /** 画面のパッドで遊ぶ機種(窓の設定を出さない) */ pub touch: bool, /** ブラウザの中で動く(窓の設定と「おわる」を出さない) */ pub web: bool,
    /** 置き場所にあるシナリオ */ pub lib: Vec<scenario::Entry>, /** 読めなかったファイル */ pub bad: Vec<String>, /** ファイルを選ぶ窓を出せる機種 */ pub can_pick: bool, /** 置き場所を見せられる機種 */ pub can_open: bool, /** 掲示板でえらんだシナリオの印。確かめている間に一覧が変わることがあるので番号では持たない */ pub tale: String, /** いま加えたシナリオ。掲示板がひらいていれば、そこを指す */ pub added: Option<String> }
impl G {
    pub fn se(&mut self, s: &'static str) { self.out.push(Out::Se(s)); }
    pub fn save(&mut self) { self.p.seed = self.rng.0; let d = save::encode(&self.p); self.out.push(Out::Save(self.slot, d)); self.saves[self.slot] = Some(self.p.clone()); }
    pub fn save_opt(&mut self) { let d = save::encode(&self.opt); self.out.push(Out::Save(OPT_SLOT, d)); }
}
pub enum Go { Stay, Pop, To(Box<dyn Scene>), Push(Box<dyn Scene>), Reset(Box<dyn Scene>) }
pub trait Scene: Send { fn tick(&mut self, g: &mut G, i: &Input) -> Go; fn draw(&self, g: &G, f: &mut Frame); fn overlay(&self) -> bool { false } }

pub struct Game { pub g: G, stack: Vec<Box<dyn Scene>>, last: Keys, rep: [i32; 4] }
impl Game {
    /// saves: 記録3つと設定(4番目)の中身
    pub fn new(seed: u32, saves: [Option<Vec<u8>>; 4]) -> Self {
        let mut it = saves.into_iter(); let mut rd = || it.next().flatten().and_then(|b| save::decode::<Player>(&b)); let s = [rd(), rd(), rd()];
        let opt = it.next().flatten().and_then(|b| save::decode::<Options>(&b)).unwrap_or_default();
        let g = G { p: Player::new("？", false, false, 1), rng: Rng::new(seed), dive: None, out: vec![], song: "title", t: 0, opt, slot: 0, saves: s, fade: 12, tmp: 0, touch: false, web: false, lib: vec![], bad: vec![], can_pick: false, can_open: false, tale: String::new(), added: None };
        Game { g, stack: vec![Box::new(misc::Title::new())], last: Keys::default(), rep: [0; 4] }
    }
    /// 置き場所にあるファイル(名前, 中身)をすべて渡す。足りないプリセットは Out::KeepScenario で書き出してもらう。増えたときに呼び直してもよい
    pub fn scenarios(&mut self, files: Vec<(String, Vec<u8>)>) { let (lib, put, bad) = scenario::library(files); self.g.lib = lib; self.g.bad = bad; self.g.out.extend(put.into_iter().map(|(n, b)| Out::KeepScenario(n, b))); }
    /// もらったファイルを検査して、よければ加える。結果は画面で知らせる
    pub fn import(&mut self, b: Vec<u8>) -> bool {
        let r = scenario::unpack(&b).and_then(|s| match self.g.lib.iter().find(|e| e.s.id == s.id) { Some(e) if e.preset => Err(format!("「{}」は、はじめから入っているシナリオです。", e.s.title)), Some(e) if e.s.ver > s.ver => Err(format!("「{}」は、もっと新しい版が入っています。", e.s.title)), _ => Ok(s) });
        let (ok, t) = match r { Ok(s) => { let t = format!("シナリオ「{}」を加えました！
難易度{}  推奨{}級
C級で、ギルドがLv{}になると挑めます。", s.title, s.stars, crate::data::RANK[s.rec], scenario::guild_lv(s.stars)); let file = scenario::file_name(&s.id); self.g.added = Some(s.id.clone()); self.g.lib.retain(|e| { let old = e.s.id == s.id; if old && e.file != file { self.g.out.push(Out::DropScenario(e.file.clone())); } !old }); self.g.out.push(Out::KeepScenario(file.clone(), b)); self.g.lib.push(scenario::Entry { s, file, preset: false }); self.g.lib.sort_by(|a, b| (a.s.stars, a.s.rec, &a.s.title).cmp(&(b.s.stars, b.s.rec, &b.s.title))); (true, t) } Err(e) => (false, format!("シナリオを加えられませんでした。\n{}", e)) };
        self.g.se(if ok { "quest" } else { "no" }); self.stack.push(Msg::one(t)); ok
    }
    /// 1/60秒ごとに呼ぶ
    pub fn tick(&mut self, k: Keys) {
        let l = self.last; let mut on = Keys { up: false, down: false, left: false, right: false, ok: k.ok && !l.ok, cancel: k.cancel && !l.cancel, menu: k.menu && !l.menu, sub: k.sub && !l.sub };
        for (n, (h, o)) in [(k.up, &mut on.up), (k.down, &mut on.down), (k.left, &mut on.left), (k.right, &mut on.right)].into_iter().enumerate() { if h { *o = self.rep[n] == 0 || self.rep[n] >= 18 && self.rep[n] % 5 == 0; self.rep[n] += 1; } else { self.rep[n] = 0; } }
        self.last = k; self.g.t = self.g.t.wrapping_add(1); if self.g.fade > 0 { self.g.fade -= 1; }
        let Some(mut s) = self.stack.pop() else { return };
        match s.tick(&mut self.g, &Input { on, held: k }) {
            Go::Stay => self.stack.push(s), Go::Pop => if self.stack.is_empty() { self.stack.push(s) },
            Go::To(n) => { if !n.overlay() { self.g.fade = 10; } self.stack.push(n); } Go::Push(n) => { if !n.overlay() { self.g.fade = 8; } self.stack.push(s); self.stack.push(n); }
            Go::Reset(n) => { self.stack.clear(); self.stack.push(n); self.g.fade = 12; }
        }
    }
    pub fn draw(&self, f: &mut Frame) {
        let mut b = self.stack.len().saturating_sub(1); while b > 0 && self.stack[b].overlay() { b -= 1; }
        for s in &self.stack[b..] { s.draw(&self.g, f); }
        if self.g.fade > 0 { let k = 16 - (self.g.fade as u16).min(12) * 4 / 3; for c in &mut f.pal { let m = |s: u16| ((*c >> s & 15) * k / 16) << s; *c = m(8) | m(4) | m(0); } }
    }
    pub fn take_out(&mut self) -> Vec<Out> { core::mem::take(&mut self.g.out) }
}

// ---- 共通部品 ----
#[derive(Clone, Default)]
pub struct Cur { pub i: usize, pub top: usize }
pub enum Pick { None, Ok(usize), Back }
impl Cur {
    pub fn step(&mut self, g: &mut G, i: &Input, n: usize, rows: usize) -> Pick {
        if n > 0 { self.i = self.i.min(n - 1); let o = self.i; if i.on.up { self.i = if self.i == 0 { n - 1 } else { self.i - 1 }; } if i.on.down { self.i = (self.i + 1) % n; } if n > rows { if i.on.left { self.i = self.i.saturating_sub(rows); } if i.on.right { self.i = (self.i + rows).min(n - 1); } } if o != self.i { g.se("cursor"); } }
        self.top = self.top.min(self.i); if self.i >= self.top + rows { self.top = self.i + 1 - rows; } self.top = self.top.min(n.saturating_sub(rows));
        if i.on.cancel { g.se("cancel"); return Pick::Back; } if i.on.ok && n > 0 { return Pick::Ok(self.i); } Pick::None
    }
}
#[derive(Clone, Default)]
pub struct Row { pub text: String, pub right: String, pub icon: &'static str, pub off: bool, pub mark: bool }
impl Row { pub fn new(t: impl Into<String>) -> Self { Row { text: t.into(), ..Default::default() } } pub fn r(mut self, s: impl Into<String>) -> Self { self.right = s.into(); self } pub fn icon(mut self, s: &'static str) -> Self { self.icon = s; self } pub fn off(mut self, b: bool) -> Self { self.off = b; self } pub fn mark(mut self, b: bool) -> Self { self.mark = b; self } }
pub const RH: i32 = 18;
pub fn list(f: &mut Frame, g: &G, x: i32, y: i32, w: i32, rows: usize, v: &[Row], c: &Cur, active: bool) {
    let top = c.top.min(v.len().saturating_sub(rows));      // 行が減ったばかりでも、下を空けない
    for (k, r) in v.iter().enumerate().skip(top).take(rows) {
        let yy = y + (k - top) as i32 * RH; if k == c.i.min(v.len() - 1) { f.rect(x, yy, w, RH - 1, if active { 6 } else { 2 }); if active && g.t / 16 % 2 == 0 { f.frame(x, yy, w, RH - 1, 8); } }
        let mut tx = x + 5; if !r.icon.is_empty() { f.spr(r.icon, tx, yy); tx += 19; } let col = if r.off { if k == c.i { 1 } else { 2 } } else if r.mark { 8 } else { 4 };
        if tx + tw(&r.text) + tw(&r.right) > x + w - 6 { f.text12(tx, yy + 2, &r.text, col); let rw = tw12(&r.right); f.text12(x + w - 5 - rw, yy + 2, &r.right, col); } else { f.text(tx, yy, &r.text, col); f.text_r(x + w - 5, yy, &r.right, col); }
    }
    if v.len() > rows { let h = rows as i32 * RH; f.rect(x + w + 1, y, 3, h, 0); let bh = (h * rows as i32 / v.len() as i32).max(8); f.rect(x + w + 1, y + (h - bh) * top as i32 / (v.len() - rows).max(1) as i32, 3, bh, 8); }
}
pub fn para(f: &mut Frame, x: i32, y: i32, cols: i32, s: &str, c: u8) -> i32 { let mut y = y; for l in wrap(s, cols) { f.text(x, y, l.trim_start(), c); y += 18; } y }
pub fn para12(f: &mut Frame, x: i32, y: i32, cols: i32, s: &str, c: u8) -> i32 { let mut y = y; for l in wrap(s, cols) { f.text12(x, y, l.trim_start(), c); y += 14; } y }

/// 送りつきの文章窓。閉じたら then を開く
pub struct Msg { pub pages: Vec<String>, pub i: usize, pub t: i32, pub then: Option<Box<dyn Scene>> }
impl Msg { pub fn new(p: Vec<String>) -> Box<Self> { Box::new(Msg { pages: p, i: 0, t: 0, then: None }) } pub fn one(s: impl Into<String>) -> Box<Self> { Self::new(vec![s.into()]) } }
impl Scene for Msg {
    fn overlay(&self) -> bool { true }
    fn tick(&mut self, g: &mut G, i: &Input) -> Go { self.t += 1; if (i.on.ok || i.on.cancel) && self.t > 8 { g.se("cursor"); self.i += 1; self.t = 0; if self.i >= self.pages.len() { return match self.then.take() { Some(n) => Go::To(n), None => Go::Pop }; } } Go::Stay }
    fn draw(&self, g: &G, f: &mut Frame) { let Some(s) = self.pages.get(self.i) else { return }; let l = wrap(s, 48); let h = 28 + 20 * l.len() as i32; let y = 170 - h / 2; f.win(110, y, 420, h); for (k, s) in l.iter().enumerate() { f.text(128, y + 13 + 20 * k as i32, s.trim_start(), if k == 0 && l.len() > 1 && self.pages.len() == 1 { 8 } else { 4 }); } if g.t / 20 % 2 == 0 { f.text(506, y + h - 20, "▼", 8); } }
}
/// 選択窓。選ばれた番号を act に渡す
pub struct Ask { pub q: String, pub opts: Vec<&'static str>, pub c: Cur, pub act: fn(&mut G, usize) -> Go }
impl Ask { pub fn new(q: impl Into<String>, opts: Vec<&'static str>, act: fn(&mut G, usize) -> Go) -> Box<Self> { Box::new(Ask { q: q.into(), opts, c: Cur::default(), act }) } }
impl Scene for Ask {
    fn overlay(&self) -> bool { true }
    fn tick(&mut self, g: &mut G, i: &Input) -> Go { match self.c.step(g, i, self.opts.len(), 8) { Pick::Back => Go::Pop, Pick::Ok(k) => { g.se("ok"); (self.act)(g, k) } _ => Go::Stay } }
    fn draw(&self, g: &G, f: &mut Frame) { let l = wrap(&self.q, 36); let h = 34 + 20 * l.len() as i32 + RH * self.opts.len() as i32; let y = 170 - h / 2; f.win(50, y, 320, h); for (k, s) in l.iter().enumerate() { f.text(66, y + 12 + 20 * k as i32, s.trim_start(), 4); } let v: Vec<Row> = self.opts.iter().map(|s| Row::new(*s)).collect(); list(f, g, 66, y + 20 + 20 * l.len() as i32, 288, 8, &v, &self.c, true); }
}
pub fn status_panel(f: &mut Frame, g: &G, x: i32, y: i32) {
    let p = &g.p; let d = p.derived();
    f.text(x, y, &p.name, 4); f.text_r(x + 212, y, &format!("Lv{} {}級", p.lv, crate::data::RANK[p.rank]), 8);
    f.text12(x, y + 22, "HP", 4); f.bar(x + 18, y + 23, 100, 10, p.hp, d.maxhp, if p.hp * 4 < d.maxhp { 6 } else { 8 }); let s = format!("{}/{}", p.hp.max(0), d.maxhp); f.text_r(x + 212, y + 19, &s, 4);
    f.text12(x, y + 40, "MP", 4); f.bar(x + 18, y + 41, 100, 10, p.mp, d.maxmp, 4); let s = format!("{}/{}", p.mp, d.maxmp); f.text_r(x + 212, y + 37, &s, 4);
}
pub fn home(g: &mut G) -> Box<dyn Scene> { town::come_home(&mut g.p); g.dive = None; Box::new(town_ui::Town::new(g, 0)) }
pub fn titles_pages(g: &mut G) -> Vec<String> { let v = g.p.check_titles(); if !v.is_empty() { g.se("quest"); } v.into_iter().map(|t| { let t = &crate::data::TITLE[t]; format!("称号「{}」を手に入れた！\n{}　効果：{}", t.0, t.1, t.2) }).collect() }
