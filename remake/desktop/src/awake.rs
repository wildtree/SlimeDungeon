//! ゲームパッドで遊んでいるあいだ、画面を消させない。
//! パッドの操作は、OSには「触っている」と数えてもらえず、遊んでいても画面が消えたりロックされたりする。
//! 最後の操作からしばらくたてば手を放すので、置きっぱなしにすれば、いつもどおり消える。
use std::time::{Duration, Instant};
/// 最後の操作から、これだけのあいだ消させない。そのあとは OS の設定の時間がたつと消える
const HOLD: Duration = Duration::from_secs(300);
#[derive(Default)]
pub struct Awake { last: Option<Instant>, on: bool, sent: Option<Instant> }
impl Awake {
    /// 毎コマ呼ぶ。used: このコマにパッドの操作があった
    pub fn tick(&mut self, used: bool, now: Instant) {
        if used { self.last = Some(now); } let want = self.last.is_some_and(|t| now.duration_since(t) < HOLD);
        if want != self.on { self.on = want; self.sent = None; os::hold(want); }
        // 「いま触った」と知らせるだけの OS では、くり返し知らせる
        if want && os::EVERY.is_some_and(|e| self.sent.is_none_or(|t| now.duration_since(t) >= e)) { self.sent = Some(now); os::poke(); }
    }
}
impl Drop for Awake { fn drop(&mut self) { if self.on { os::hold(false); } } }

#[cfg(windows)]
mod os {
    use std::time::Duration;
    #[link(name = "kernel32")] extern "system" { fn SetThreadExecutionState(flags: u32) -> u32; }
    const CONTINUOUS: u32 = 0x8000_0000; const SYSTEM: u32 = 1; const DISPLAY: u32 = 2;
    pub const EVERY: Option<Duration> = None;
    /// 返り値は前の状態(0: 失敗)
    pub fn hold(on: bool) -> u32 { unsafe { SetThreadExecutionState(if on { CONTINUOUS | SYSTEM | DISPLAY } else { CONTINUOUS }) } }
    pub fn poke() {}
    #[test] fn 画面を消させない頼みが通る() { assert_ne!(hold(true), 0); assert_eq!(hold(false), CONTINUOUS | SYSTEM | DISPLAY); assert_eq!(hold(false), CONTINUOUS); }
}
#[cfg(not(windows))]
mod os {
    use std::{process::{Command, Stdio}, time::Duration};
    pub const EVERY: Option<Duration> = Some(Duration::from_secs(30));
    pub fn hold(_: bool) -> u32 { 1 }
    /// 道具がなければ何もしない
    pub fn poke() {
        #[cfg(target_os = "macos")] let (c, a): (&str, &[&str]) = ("caffeinate", &["-u", "-t", "40"]);
        #[cfg(not(target_os = "macos"))] let (c, a): (&str, &[&str]) = ("xdg-screensaver", &["reset"]);
        std::thread::spawn(move || { let _ = Command::new(c).args(a).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status(); });
    }
}
#[test] fn 触っているあいだだけ画面を消させない() {
    let t = Instant::now(); let s = Duration::from_secs; let mut a = Awake::default(); a.tick(false, t); assert!(!a.on); a.tick(true, t); assert!(a.on);
    a.tick(false, t + s(299)); assert!(a.on); a.tick(true, t + s(299)); a.tick(false, t + s(598)); assert!(a.on); a.tick(false, t + s(599)); assert!(!a.on); a.tick(true, t + s(9999)); assert!(a.on);
}
