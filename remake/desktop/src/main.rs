//! 窓・鍵盤・ゲームパッド・音・記録ファイル。遊びの中身はすべて slime_core にある。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod files; mod pick; mod screen;
#[cfg(feature = "gamepad")] mod awake;
#[cfg(any(feature = "sound", test))] mod synth;
#[cfg(feature = "sound")] mod audio;
#[cfg(not(feature = "sound"))] mod audio { pub struct Audio; impl Audio { pub fn new() -> Self { Audio } pub fn song(&mut self, _: &'static str) {} pub fn se(&self, _: &'static str) {} pub fn vol(&mut self, _: u8, _: u8) {} } }
use slime_core::{gfx::{self, Frame, H, W}, save, ui::{Game, Keys, Options, Out}};
use std::{num::NonZeroU32, path::{Path, PathBuf}, rc::Rc, sync::mpsc::{channel, Receiver, TryRecvError}, time::{Duration, Instant}};
use winit::{application::ApplicationHandler, dpi::PhysicalSize, event::{ElementState, WindowEvent}, event_loop::{ActiveEventLoop, ControlFlow, EventLoop}, keyboard::{KeyCode, PhysicalKey}, window::{Fullscreen, Icon, Window, WindowId}};
type Surf = softbuffer::Surface<Rc<Window>, Rc<Window>>;
const TICK: Duration = Duration::from_nanos(16_666_667);
struct App { game: Game, frame: Frame, win: Option<(Rc<Window>, Surf)>, down: [bool; 16], tap: [bool; 16], alt: bool, next: Instant, audio: audio::Audio, applied: (bool, u8), shown: Vec<u8>, pal: [u16; 16], dirty: bool, scaler: screen::Scaler, /** ファイルを選ぶ窓を出している間、その答えを待つ */ picking: Option<Receiver<Option<PathBuf>>>, tales: Vec<(String, Vec<u8>)>, #[cfg(feature = "gamepad")] pad: Option<gilrs::Gilrs>, #[cfg(feature = "gamepad")] awake: awake::Awake, #[cfg(feature = "gamepad")] gate: Gate }
/// 0-3:上下左右 4:決定 5:取消 6:手帳 7:補助。同じ働きの鍵が二つあっても取り違えないよう別々に覚える
fn slot(k: KeyCode) -> Option<usize> { Some(match k { KeyCode::ArrowUp => 0, KeyCode::ArrowDown => 1, KeyCode::ArrowLeft => 2, KeyCode::ArrowRight => 3, KeyCode::KeyX => 4, KeyCode::KeyZ => 5, KeyCode::KeyS => 6, KeyCode::KeyA => 7, KeyCode::Numpad8 => 8, KeyCode::Numpad2 => 9, KeyCode::Numpad4 => 10, KeyCode::Numpad6 => 11, KeyCode::Enter | KeyCode::NumpadEnter => 12, KeyCode::Escape | KeyCode::Backspace => 13, KeyCode::Space => 14, KeyCode::Tab => 15, _ => return None }) }
/// ゲームパッドは、窓が前にないときも読めてしまうので、そのあいだは通さない
#[cfg(feature = "gamepad")] #[derive(Default)] struct Gate { focus: bool, /** 前に出たときに押されていたものを、いちど離すまで待つ */ wait: bool }
#[cfg(feature = "gamepad")] fn bits(k: &Keys) -> [bool; 8] { [k.up, k.down, k.left, k.right, k.ok, k.cancel, k.menu, k.sub] }
#[cfg(feature = "gamepad")] fn merge(a: Keys, b: Keys) -> Keys { Keys { up: a.up || b.up, down: a.down || b.down, left: a.left || b.left, right: a.right || b.right, ok: a.ok || b.ok, cancel: a.cancel || b.cancel, menu: a.menu || b.menu, sub: a.sub || b.sub } }
#[cfg(feature = "gamepad")] impl Gate {
    fn focus(&mut self, on: bool) { self.wait = on && (self.wait || !self.focus); self.focus = on; }
    fn pass(&mut self, k: Keys) -> Keys { if self.focus && self.wait && !bits(&k).contains(&true) { self.wait = false; } if self.focus && !self.wait { k } else { Keys::default() } }
}
#[cfg(all(test, feature = "gamepad"))] #[test] fn 窓が前にないとパッドは効かない() {
    let ok = || Keys { ok: true, ..Keys::default() }; let mut g = Gate::default(); assert!(!g.pass(ok()).ok); g.focus(true); assert!(!g.pass(ok()).ok); g.pass(Keys::default()); assert!(g.pass(ok()).ok);
    g.focus(false); assert!(!g.pass(ok()).ok); g.pass(Keys::default()); g.focus(true); assert!(!g.pass(ok()).ok); g.focus(true); g.pass(Keys::default()); assert!(g.pass(ok()).ok);
}
impl App {
    fn new() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| (d.as_nanos() >> 10) as u32);
        let mut game = Game::new(seed, files::load()); game.g.can_pick = pick::available(); game.g.can_open = true; let tales = files::scenarios(); game.scenarios(tales.clone());
        App { game, picking: None, tales, frame: Frame::new(), win: None, down: [false; 16], tap: [false; 16], alt: false, next: Instant::now(), audio: audio::Audio::new(), applied: (false, 0), shown: vec![], pal: [0; 16], dirty: true, scaler: Default::default(), #[cfg(feature = "gamepad")] pad: gilrs::Gilrs::new().ok(), #[cfg(feature = "gamepad")] awake: Default::default(), #[cfg(feature = "gamepad")] gate: Gate::default() }
    }
    fn keys(&mut self) -> Keys {
        let v: Vec<bool> = (0..16).map(|i| self.down[i] || self.tap[i]).collect(); self.tap = [false; 16];
        let keys = Keys { up: v[0] || v[8], down: v[1] || v[9], left: v[2] || v[10], right: v[3] || v[11], ok: v[4] || v[12] || v[14], cancel: v[5] || v[13], menu: v[6] || v[15], sub: v[7] };
        #[cfg(feature = "gamepad")] if let Some(g) = &mut self.pad { use gilrs::{Axis, Button as B, EventType as E}; self.gate.focus(self.win.as_ref().is_some_and(|w| w.0.has_focus()));
            // 傾きっぱなしのスティックの細かなゆれは、操作に数えない
            let mut used = false; while let Some(e) = g.next_event() { used |= match e.event { E::ButtonPressed(..) | E::ButtonReleased(..) => true, E::AxisChanged(_, v, _) => v.abs() > 0.5, _ => false }; } self.awake.tick(used && self.gate.focus, Instant::now()); let mut k = Keys::default();
            for (_, p) in g.gamepads() { let (x, y) = (p.value(Axis::LeftStickX), p.value(Axis::LeftStickY)); let h = |b| p.is_pressed(b);
            k.up |= h(B::DPadUp) || y > 0.5 && y > x.abs(); k.down |= h(B::DPadDown) || y < -0.5 && -y > x.abs(); k.left |= h(B::DPadLeft) || x < -0.5 && -x >= y.abs(); k.right |= h(B::DPadRight) || x > 0.5 && x >= y.abs(); k.ok |= h(B::South); k.cancel |= h(B::East); k.menu |= h(B::North) || h(B::Start); k.sub |= h(B::West) || h(B::LeftTrigger); }
            return merge(keys, self.gate.pass(k)); }
        keys
    }
    fn tick(&mut self, el: &ActiveEventLoop) {
        let k = self.keys(); self.game.tick(k); let mut last: [Option<Vec<u8>>; 4] = Default::default(); let mut gone = [false; 4];
        for o in self.game.take_out() { match o { Out::Se(s) => self.audio.se(s), Out::Save(n, b) => { last[n] = Some(b); gone[n] = false; } Out::Delete(n) => { last[n] = None; gone[n] = true; } Out::Quit => el.exit(),
            Out::KeepScenario(n, b) => if let Err(e) = files::keep_scenario(&n, &b) { eprintln!("シナリオを置けません: {n}: {e}"); }, Out::DropScenario(n) => if let Err(e) = files::drop_scenario(&n) { eprintln!("シナリオを消せません: {n}: {e}"); },
            Out::OpenFolder => { self.unfull(); pick::open(&files::folder()); }
            Out::PickScenario => if self.picking.is_none() { self.unfull(); let (tx, rx) = channel(); let w = self.handle(); std::thread::spawn(move || { let _ = tx.send(pick::pick(w)); }); self.picking = Some(rx); } } }
        if let Some(rx) = &self.picking { match rx.try_recv() { Ok(p) => { self.picking = None; if let Some(p) = p { self.import(&p); } } Err(TryRecvError::Disconnected) => self.picking = None, Err(TryRecvError::Empty) => {} } }
        for n in 0..4 { if gone[n] { files::delete(n); } if let Some(b) = &last[n] { if let Err(e) = files::store(n, b) { eprintln!("記録できません: {e}"); if let Some((w, _)) = &self.win { w.set_title(&format!("スライムダンジョン ― 記録できません: {e}")); } } } }
        let o = &self.game.g.opt; self.audio.song(self.game.g.song); self.audio.vol(o.bgm, o.se); self.apply();
    }
    fn import(&mut self, p: &Path) { self.game.import(files::read_scenario(p)); }
    /// 置き場所の中身が変わっていたら読み直す
    fn rescan(&mut self) { let v = files::scenarios(); if v != self.tales { self.tales = v.clone(); self.game.scenarios(v); } }
    /// 全画面のままだと、ほかの窓が後ろに隠れるので外す
    fn unfull(&mut self) { if self.game.g.opt.full { self.game.g.opt.full = false; self.apply(); } }
    /// ファイルを選ぶ窓の親にする
    fn handle(&self) -> isize { #[cfg(windows)] if let Some((w, _)) = &self.win { use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle}; if let Ok(RawWindowHandle::Win32(h)) = w.window_handle().map(|h| h.as_raw()) { return h.hwnd.get(); } } 0 }
    /// 設定の画面の大きさを窓に反映する
    fn apply(&mut self) {
        let o = &self.game.g.opt; let now = (o.full, o.scale); if now == self.applied { return; } let Some((w, _)) = &self.win else { return }; let old = self.applied; self.applied = now;
        if now.0 != old.0 { w.set_fullscreen(now.0.then_some(Fullscreen::Borderless(None))); w.set_cursor_visible(!now.0); }
        if !now.0 { let _ = w.request_inner_size(PhysicalSize::new(W as u32 * now.1 as u32, H as u32 * now.1 as u32)); }
    }
    fn paint(&mut self) {
        let Some((w, s)) = &mut self.win else { return }; let sz = w.inner_size(); let (Some(a), Some(b)) = (NonZeroU32::new(sz.width), NonZeroU32::new(sz.height)) else { return };
        self.game.draw(&mut self.frame); if !self.dirty && self.shown == self.frame.px && self.pal == self.frame.pal { return; } self.shown.clone_from(&self.frame.px); self.pal = self.frame.pal; self.dirty = false;
        if s.resize(a, b).is_err() { return; } let Ok(mut buf) = s.buffer_mut() else { return }; self.scaler.draw(&self.frame.px, &self.frame.pal, &mut buf, sz.width as usize, sz.height as usize); w.pre_present_notify(); let _ = buf.present();
    }
}
fn icon() -> Option<Icon> { let i = gfx::img("m00_0")?; let mut f = Frame::new(); f.master(); f.clear(255); f.spr("m00_0", 0, 0); let (w, h) = (i.w as usize, i.h as usize); let mut v = vec![]; for y in 0..h * 2 { for x in 0..w * 2 { let c = f.px[y / 2 * W as usize + x / 2]; v.extend(if c > 15 { [0; 4] } else { let p = f.pal[c as usize]; [(p >> 8 & 15) as u8 * 17, (p >> 4 & 15) as u8 * 17, (p & 15) as u8 * 17, 255] }); } } Icon::from_rgba(v, w as u32 * 2, h as u32 * 2).ok() }
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.win.is_some() { return; } let o = &mut self.game.g.opt;
        if let Some(m) = el.primary_monitor().or_else(|| el.available_monitors().next()) { let s = m.size(); while o.scale > 1 && (W as u32 * o.scale as u32 > s.width || H as u32 * o.scale as u32 + 80 > s.height) { o.scale -= 1; } }
        self.applied = (o.full, o.scale); let a = Window::default_attributes().with_title("スライムダンジョン").with_window_icon(icon()).with_inner_size(PhysicalSize::new(W as u32 * o.scale as u32, H as u32 * o.scale as u32)).with_min_inner_size(PhysicalSize::new(W as u32 / 2, H as u32 / 2)).with_fullscreen(o.full.then_some(Fullscreen::Borderless(None)));
        // 窓とアプリの登録(slimedungeon.desktop)を結びつける名前。これがないとタスクバーの絵が出ない
        #[cfg(target_os = "linux")] let a = winit::platform::wayland::WindowAttributesExtWayland::with_name(a, "slimedungeon", "slimedungeon");
        let made = el.create_window(a).map_err(|e| e.to_string()).and_then(|w| { let w = Rc::new(w); let c = softbuffer::Context::new(w.clone()).map_err(|e| e.to_string())?; let s = Surf::new(&c, w.clone()).map_err(|e| e.to_string())?; Ok((w, s)) });
        match made { Ok(w) => { w.0.set_cursor_visible(!self.applied.0); self.win = Some(w); self.next = Instant::now(); } Err(e) => { eprintln!("窓を開けません: {e}"); el.exit(); } }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => el.exit(), WindowEvent::RedrawRequested => { self.dirty = true; self.paint(); } WindowEvent::Resized(_) => self.dirty = true,
            WindowEvent::DroppedFile(p) => self.import(&p), WindowEvent::Focused(true) => self.rescan(),
            WindowEvent::Focused(false) => { self.down = [false; 16]; self.alt = false; } WindowEvent::ModifiersChanged(m) => self.alt = m.state().alt_key(),
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => { let PhysicalKey::Code(k) = event.physical_key else { return }; let d = event.state == ElementState::Pressed;
                if d && !event.repeat && (k == KeyCode::F11 || k == KeyCode::Enter && self.alt) { let o = &mut self.game.g.opt; o.full = !o.full; let _ = files::store(3, &save::encode::<Options>(o)); self.apply(); return; } if self.alt { return; }
                if let Some(i) = slot(k) { if d && !event.repeat { self.tap[i] = true; } self.down[i] = d; } }
            _ => {} }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now(); let mut n = 0; while self.next <= now { self.next += TICK; n += 1; if n <= 4 { self.tick(el); } else { self.next = now + TICK; } } if n > 0 { self.paint(); } el.set_control_flow(ControlFlow::WaitUntil(self.next));
    }
}
/// 窓枠を描く部品が使う acosf は、新しいglibcで作ると「glibc 2.43以上」を求めてしまう。
/// 自前で用意しておけば、作った場所より古いLinux(glibc 2.39〜。Ubuntu 24.04など)でも動く。
#[cfg(all(target_os = "linux", target_env = "gnu"))] #[no_mangle] pub extern "C" fn acosf(x: f32) -> f32 { (x as f64).acos() as f32 }
fn main() { match EventLoop::new() { Ok(l) => { let mut a = App::new(); if let Err(e) = l.run_app(&mut a) { eprintln!("{e}"); std::process::exit(1); } } Err(e) => { eprintln!("画面を用意できません: {e}"); std::process::exit(1); } } }
