//! Web版の橋渡し(WebAssembly)。static/ のJavaScriptから呼ばれる。外部ライブラリは使わない。
//! 受け渡しは数値と共有メモリだけ。起きたこと(効果音・記録など)は tick のあとに ev() から読んでもらう。
//! 遊びの部分と音の部分は別々に動く(音は AudioWorklet の中で、もう一つ同じwasmを動かす)。
#[path = "../../desktop/src/synth.rs"] mod synth;
use slime_core::{gfx::{Frame, H, W}, player::Player, save, sound::{SES, SONGS}, ui::{Game, Keys, Options, Out}};
use std::sync::{Mutex, MutexGuard};
use synth::{Cmd, Synth};

struct App { game: Game, frame: Frame, shown: Vec<u8>, pal: [u16; 16], rgba: Vec<u8>, ev: Vec<u8>, song: &'static str, vol: (u8, u8) }
static APP: Mutex<Option<App>> = Mutex::new(None);
static BUF: Mutex<Vec<u8>> = Mutex::new(vec![]);
static SAVES: Mutex<[Option<Vec<u8>>; 4]> = Mutex::new([None, None, None, None]);
static TALES: Mutex<Vec<(String, Vec<u8>)>> = Mutex::new(vec![]);
static SOUND: Mutex<Option<(Synth, Vec<f32>)>> = Mutex::new(None);
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

/// JavaScriptから中身を書き込んでもらう場所
#[no_mangle] pub extern "C" fn buf(n: usize) -> *mut u8 { let mut b = lock(&BUF); *b = vec![0; n]; b.as_mut_ptr() }
/// bufに書いた記録を読み込む(0-2:記録 3:設定)。壊れていれば0を返して何もしない
#[no_mangle] pub extern "C" fn put(n: usize) -> i32 {
    let b = std::mem::take(&mut *lock(&BUF)); let ok = match n { 0..=2 => save::decode::<Player>(&b).is_some(), 3 => save::decode::<Options>(&b).is_some(), _ => false };
    if ok { lock(&SAVES)[n] = Some(b); } ok as i32
}
/// bufに書いたシナリオ(名前 0 中身)を、置き場所の一つとして加える。startの前に呼ぶ
#[no_mangle] pub extern "C" fn tale() { let b = std::mem::take(&mut *lock(&BUF)); if let Some(i) = b.iter().position(|c| *c == 0) { if let Ok(n) = String::from_utf8(b[..i].to_vec()) { lock(&TALES).push((n, b[i + 1..].to_vec())); } } }
/// bufに書いた、選ばれたシナリオのファイルを検査して加える(結果はゲームの画面に出る)
#[no_mangle] pub extern "C" fn import() -> i32 { let b = std::mem::take(&mut *lock(&BUF)); lock(&APP).as_mut().map_or(0, |a| a.game.import(b) as i32) }
#[no_mangle] pub extern "C" fn start(seed: u32) {
    let mut game = Game::new(seed, std::mem::take(&mut *lock(&SAVES))); game.g.web = true; game.g.can_pick = true; game.scenarios(std::mem::take(&mut *lock(&TALES)));
    *lock(&APP) = Some(App { game, frame: Frame::new(), shown: vec![], pal: [0; 16], rgba: vec![255; (W * H * 4) as usize], ev: vec![], song: "", vol: (255, 255) });
}
/// 画面のパッドを出しているか(設定画面の案内が変わる)
#[no_mangle] pub extern "C" fn touch(on: i32) { if let Some(a) = lock(&APP).as_mut() { a.game.g.touch = on != 0; } }
/// 1/60秒進め、起きたことの長さ(バイト数)を返す。
/// 1件は [種類, 値1, 値2, 0, 長さ(4バイト), 中身]。種類 1:効果音 2:曲 3:音量 4:記録する 5:記録を消す
/// 6:シナリオを置く(名前 0 中身) 7:シナリオを消す(名前) 8:シナリオのファイルを選んでもらう
#[no_mangle] pub extern "C" fn tick(k: u32) -> usize {
    let mut g = lock(&APP); let Some(a) = g.as_mut() else { return 0 }; let b = |n: u32| k >> n & 1 != 0; a.ev.clear();
    a.game.tick(Keys { up: b(0), down: b(1), left: b(2), right: b(3), ok: b(4), cancel: b(5), menu: b(6), sub: b(7) });
    let ev = &mut a.ev; let mut add = |k: u8, x: u8, y: u8, d: &[u8]| { ev.extend([k, x, y, 0]); ev.extend((d.len() as u32).to_le_bytes()); ev.extend(d); };
    for o in a.game.take_out() { match o { Out::Se(s) => if let Some(i) = SES.iter().position(|x| x.0 == s) { add(1, i as u8, 0, &[]); }, Out::Save(n, d) => add(4, n as u8, 0, &d), Out::Delete(n) => add(5, n as u8, 0, &[]), Out::Quit | Out::OpenFolder => {}
        Out::KeepScenario(n, d) => { let mut v = n.into_bytes(); v.push(0); v.extend(d); add(6, 0, 0, &v); } Out::DropScenario(n) => add(7, 0, 0, n.as_bytes()), Out::PickScenario => add(8, 0, 0, &[]) } }
    if a.song != a.game.g.song { a.song = a.game.g.song; add(2, SONGS.iter().position(|x| x.0 == a.song).map_or(255, |i| i as u8), 0, &[]); }
    let v = (a.game.g.opt.bgm, a.game.g.opt.se); if a.vol != v { a.vol = v; add(3, v.0, v.1, &[]); } a.ev.len()
}
#[no_mangle] pub extern "C" fn ev() -> *const u8 { lock(&APP).as_ref().map_or(std::ptr::null(), |a| a.ev.as_ptr()) }
/// 640x400のRGBA。前と同じ絵なら0
#[no_mangle] pub extern "C" fn draw() -> *const u8 {
    let mut g = lock(&APP); let Some(a) = g.as_mut() else { return std::ptr::null() }; a.game.draw(&mut a.frame); if a.shown == a.frame.px && a.pal == a.frame.pal { return std::ptr::null(); }
    a.shown.clone_from(&a.frame.px); a.pal = a.frame.pal; let c = a.pal.map(|p| [(p >> 8 & 15) as u8 * 17, (p >> 4 & 15) as u8 * 17, (p & 15) as u8 * 17, 255]);
    for (p, o) in a.shown.iter().zip(a.rgba.chunks_exact_mut(4)) { o.copy_from_slice(&c[*p as usize & 15]); } a.rgba.as_ptr()
}
#[no_mangle] pub extern "C" fn audio_init(rate: u32) { *lock(&SOUND) = Some((Synth::new(rate), vec![])); }
/// tickの 1:効果音 2:曲 3:音量 をそのまま渡す
#[no_mangle] pub extern "C" fn audio_cmd(k: u32, x: usize, y: usize) {
    let mut g = lock(&SOUND); let Some((s, _)) = g.as_mut() else { return };
    match k { 1 => if let Some(e) = SES.get(x) { s.cmd(Cmd::Se(e.0)); }, 2 => s.cmd(Cmd::Song(SONGS.get(x).map_or("", |e| e.0))), 3 => s.cmd(Cmd::Vol(x as u8, y as u8)), _ => {} }
}
/// n個ぶんの音を作る。左n個、右n個の順に並ぶ
#[no_mangle] pub extern "C" fn audio(n: usize) -> *const f32 {
    let mut g = lock(&SOUND); let Some((s, o)) = g.as_mut() else { return std::ptr::null() }; o.resize(n * 2, 0.0); for i in 0..n { let v = s.next(); o[i] = v[0]; o[n + i] = v[1]; } o.as_ptr()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn 起きたことが順に並ぶ() {
        buf(3); assert_eq!(put(0), 0); let d = save::encode(&Options::default()); let p = buf(d.len()); unsafe { std::slice::from_raw_parts_mut(p, d.len()) }.copy_from_slice(&d); assert_eq!(put(3), 1);
        start(1); let n = tick(0); let e = unsafe { std::slice::from_raw_parts(ev(), n) }; assert_eq!(e[0], 6); assert_eq!(e[1..].windows(6).filter(|w| w == b".slsc\0").count(), slime_core::scenario::PRESET.len()); let e = &e[n - 16..]; assert_eq!((e[0], SONGS[e[1] as usize].0), (2, "title")); assert_eq!(&e[8..11], &[3, 7, 8]); assert!(!draw().is_null() && draw().is_null());
        assert!(tick(2) >= 8); assert_eq!(unsafe { *ev() }, 1); assert!(SES.len() < 255 && SONGS.len() < 255);
    }
}
