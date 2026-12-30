//! ファイルを選ぶ窓と、フォルダをひらくこと。OSにあるものを使い、部品は増やさない。
use std::{path::{Path, PathBuf}, process::Command};
#[cfg(windows)]
pub fn available() -> bool { true }
/// 選ばれるまで戻らないので、別のスレッドで呼ぶ。owner: 親の窓(Windowsだけ)
#[cfg(windows)]
pub fn pick(owner: isize) -> Option<PathBuf> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    #[repr(C)] struct Ofn { size: u32, owner: isize, inst: isize, filter: *const u16, custom: *mut u16, max_custom: u32, index: u32, file: *mut u16, max_file: u32, title: *mut u16, max_title: u32, dir: *const u16, caption: *const u16, flags: u32, off: u16, ext: u16, def: *const u16, data: isize, hook: isize, tpl: *const u16, rsv: isize, rsv2: u32, ex: u32 }
    #[link(name = "comdlg32")] extern "system" { fn GetOpenFileNameW(o: *mut Ofn) -> i32; }
    let w = |s: &str| -> Vec<u16> { std::ffi::OsStr::new(s).encode_wide().chain([0]).collect() };
    let (filter, title) = (w("シナリオ (*.slsc)\0*.slsc\0すべてのファイル\0*.*\0"), w("シナリオのファイルをえらぶ")); let mut file = vec![0u16; 32768];
    // 新しい形の窓・あるファイルだけ・今の場所を変えない・読み取り専用の欄を出さない
    let mut o = Ofn { size: std::mem::size_of::<Ofn>() as u32, owner, inst: 0, filter: filter.as_ptr(), custom: std::ptr::null_mut(), max_custom: 0, index: 1, file: file.as_mut_ptr(), max_file: file.len() as u32, title: std::ptr::null_mut(), max_title: 0, dir: std::ptr::null(), caption: title.as_ptr(), flags: 0x80000 | 0x1000 | 0x800 | 0x8 | 0x4, off: 0, ext: 0, def: std::ptr::null(), data: 0, hook: 0, tpl: std::ptr::null(), rsv: 0, rsv2: 0, ex: 0 };
    if unsafe { GetOpenFileNameW(&mut o) } == 0 { return None; } let n = file.iter().position(|c| *c == 0)?; Some(std::ffi::OsString::from_wide(&file[..n]).into())
}
#[cfg(not(windows))] const TOOLS: &[(&str, &[&str])] = if cfg!(target_os = "macos") { &[("osascript", &["-e", "POSIX path of (choose file with prompt \"シナリオのファイルをえらぶ\")"])] } else { &[("zenity", &["--file-selection", "--title=シナリオのファイルをえらぶ", "--file-filter=*.slsc"]), ("kdialog", &["--getopenfilename", ".", "*.slsc"])] };
#[cfg(not(windows))] fn tool() -> Option<&'static (&'static str, &'static [&'static str])> { let p = std::env::var_os("PATH")?; TOOLS.iter().find(|t| std::env::split_paths(&p).any(|d| d.join(t.0).is_file())) }
#[cfg(not(windows))] pub fn available() -> bool { tool().is_some() }
#[cfg(not(windows))] pub fn pick(_: isize) -> Option<PathBuf> { let t = tool()?; let o = Command::new(t.0).args(t.1).output().ok()?; let s = String::from_utf8(o.stdout).ok()?; let s = s.trim_end_matches('\n'); if o.status.success() && !s.is_empty() { Some(s.into()) } else { None } }

pub fn open(d: &Path) { let _ = std::fs::create_dir_all(d); let c = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" }; if let Err(e) = Command::new(c).arg(d).spawn() { eprintln!("{c}: {e}"); } }
