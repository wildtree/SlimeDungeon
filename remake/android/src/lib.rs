//! Android版の橋渡し。Java側(java/)から呼ばれ、画面・音・記録ファイルを受け渡す。
//! Javaとのやりとりは数値と「直接ByteBuffer」だけにして、外部ライブラリを使わない。
#[path = "../../desktop/src/files.rs"] mod files;
#[path = "../../desktop/src/synth.rs"] mod synth;
use slime_core::{gfx::{Frame, H, W}, ui::{Game, Keys, Out}};
use std::{ffi::c_void, sync::{mpsc::{channel, Receiver, Sender}, Mutex, MutexGuard}};
use synth::{Cmd, Synth};

struct App { game: Game, frame: Frame, shown: Vec<u8>, pal: [u16; 16], tx: Sender<Cmd>, song: &'static str, vol: (u8, u8) }
static APP: Mutex<Option<App>> = Mutex::new(None);
/// 音は別のスレッドで作るので、遊びの処理を待たずに済むよう分けて持つ
static SOUND: Mutex<Option<(Synth, Receiver<Cmd>)>> = Mutex::new(None);
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

type Env = *mut *const [*const c_void; 232];
type Obj = *mut c_void;
/// 直接ByteBufferの中身。JNIの関数表の230番(GetDirectBufferAddress)と231番(GetDirectBufferCapacity)
unsafe fn bytes<'a>(env: Env, buf: Obj) -> &'a mut [u8] {
    let t = &**env;
    let addr: extern "system" fn(Env, Obj) -> *mut u8 = std::mem::transmute(t[230]);
    let cap: extern "system" fn(Env, Obj) -> i64 = std::mem::transmute(t[231]);
    let (p, n) = (addr(env, buf), cap(env, buf));
    if p.is_null() || n <= 0 { &mut [] } else { std::slice::from_raw_parts_mut(p, n as usize) }
}

/// 遊びを用意する。すでに動いていれば(画面の作り直しなど)そのまま続ける。
#[no_mangle]
pub unsafe extern "system" fn Java_jp_wildtree_android_apps_slimedungeon_Native_init(env: Env, _: Obj, dir: Obj, seed: i32, rate: i32) {
    let mut a = lock(&APP); if a.is_some() { return; }
    std::env::set_var("SLIME_DUNGEON_DATA", String::from_utf8_lossy(bytes(env, dir)).as_ref());
    let (tx, rx) = channel(); *lock(&SOUND) = Some((Synth::new(rate as u32), rx));
    let mut game = Game::new(seed as u32, files::load()); game.g.touch = true; game.g.can_pick = true; game.scenarios(files::scenarios());
    *a = Some(App { game, frame: Frame::new(), shown: vec![], pal: [0; 16], tx, song: "", vol: (255, 255) });
}
/// もらったシナリオのファイルを検査して加える(結果はゲームの画面に出る)。len: 中身の長さ
#[no_mangle]
pub unsafe extern "system" fn Java_jp_wildtree_android_apps_slimedungeon_Native_scenario(env: Env, _: Obj, buf: Obj, len: i32) {
    let b = bytes(env, buf); let b = b[..(len.max(0) as usize).min(b.len())].to_vec(); if let Some(a) = lock(&APP).as_mut() { a.game.import(b); }
}
/// 1/60秒進める。戻り値 1:おわる 2:記録できなかった 4:シナリオのファイルを選んでもらう
#[no_mangle]
pub extern "system" fn Java_jp_wildtree_android_apps_slimedungeon_Native_tick(_: Env, _: Obj, k: i32) -> i32 {
    let mut g = lock(&APP); let Some(a) = g.as_mut() else { return 0 }; let b = |n: i32| k >> n & 1 != 0; let mut ret = 0;
    a.game.tick(Keys { up: b(0), down: b(1), left: b(2), right: b(3), ok: b(4), cancel: b(5), menu: b(6), sub: b(7) });
    for o in a.game.take_out() { match o {
        Out::Se(s) => { let _ = a.tx.send(Cmd::Se(s)); }
        Out::Save(n, b) => if files::store(n, &b).is_err() { ret |= 2; },
        Out::Delete(n) => files::delete(n), Out::Quit => ret |= 1,
        Out::KeepScenario(n, b) => if files::keep_scenario(&n, &b).is_err() { ret |= 2; }, Out::DropScenario(n) => { let _ = files::drop_scenario(&n); } Out::PickScenario => ret |= 4, Out::OpenFolder => {} } }
    if a.song != a.game.g.song { a.song = a.game.g.song; let _ = a.tx.send(Cmd::Song(a.song)); }
    let v = (a.game.g.opt.bgm, a.game.g.opt.se); if a.vol != v { a.vol = v; let _ = a.tx.send(Cmd::Vol(v.0, v.1)); }
    if ret & 1 != 0 { *g = None; *lock(&SOUND) = None; } ret
}
/// 画面をscale倍のRGBAで書き出す。前と同じ絵なら0を返して何もしない(force=1なら必ず書く)
#[no_mangle]
pub unsafe extern "system" fn Java_jp_wildtree_android_apps_slimedungeon_Native_draw(env: Env, _: Obj, out: Obj, scale: i32, force: i32) -> i32 {
    let mut g = lock(&APP); let Some(a) = g.as_mut() else { return 0 }; a.game.draw(&mut a.frame);
    if force == 0 && a.shown == a.frame.px && a.pal == a.frame.pal { return 0; }
    let k = scale.max(1) as usize; let o = bytes(env, out); if o.len() < (W * H) as usize * k * k * 4 { return 0; }
    a.shown.clone_from(&a.frame.px); a.pal = a.frame.pal; expand(&a.frame.px, &a.pal, k, o); 1
}
fn expand(px: &[u8], pal: &[u16; 16], k: usize, o: &mut [u8]) {
    let (w, line) = (W as usize, W as usize * k * 4); let c = pal.map(|p| [(p >> 8 & 15) as u8 * 17, (p >> 4 & 15) as u8 * 17, (p & 15) as u8 * 17, 255]);
    for (src, dst) in px.chunks_exact(w).zip(o.chunks_exact_mut(line * k)) {
        let (first, rest) = dst.split_at_mut(line);
        for (p, d) in src.iter().zip(first.chunks_exact_mut(k * 4)) { for q in d.chunks_exact_mut(4) { q.copy_from_slice(&c[*p as usize & 15]); } }
        for r in rest.chunks_exact_mut(line) { r.copy_from_slice(first); }
    }
}
/// 音を作る。16bit・左右交互
#[no_mangle]
pub unsafe extern "system" fn Java_jp_wildtree_android_apps_slimedungeon_Native_audio(env: Env, _: Obj, out: Obj) {
    let o = bytes(env, out); let mut g = lock(&SOUND); let Some((s, rx)) = g.as_mut() else { o.fill(0); return }; while let Ok(c) = rx.try_recv() { s.cmd(c); }
    for f in o.chunks_exact_mut(4) { let v = s.next(); for k in 0..2 { f[k * 2..k * 2 + 2].copy_from_slice(&((v[k].clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn 拡大しても色と位置が合う() {
        let mut px = vec![0u8; (W * H) as usize]; px[W as usize + 2] = 5; let mut pal = [0u16; 16]; pal[5] = 0xf80; let k = 3; let mut o = vec![0; px.len() * k * k * 4]; expand(&px, &pal, k, &mut o);
        let at = |x: usize, y: usize| { let i = (y * W as usize * k + x) * 4; [o[i], o[i + 1], o[i + 2], o[i + 3]] };
        assert_eq!(at(6, 3), [255, 136, 0, 255]); assert_eq!(at(8, 5), [255, 136, 0, 255]); assert_eq!(at(9, 5), [0, 0, 0, 255]); assert_eq!(at(6, 6), [0, 0, 0, 255]); assert_eq!(at(1919, 1199), [0, 0, 0, 255]);
    }
}
