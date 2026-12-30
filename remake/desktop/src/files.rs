//! 記録とシナリオのファイル。記録は一度別名で書いてから入れ替え、前回分を .bak に残す。
use slime_core::{player::Player, save, scenario::{EXT, MAX_FILE}, ui::Options}; use std::{fs, io, path::{Path, PathBuf}};
const NAME: [&str; 4] = ["slot1.sav", "slot2.sav", "slot3.sav", "options.dat"];
fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("SLIME_DUNGEON_DATA") { return d.into(); } let e = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let b = if cfg!(windows) { e("APPDATA") } else if cfg!(target_os = "macos") { e("HOME").map(|h| h.join("Library/Application Support")) } else { e("XDG_DATA_HOME").or_else(|| e("HOME").map(|h| h.join(".local/share"))) }; b.unwrap_or_else(|| ".".into()).join("WildTreeJP").join("SlimeDungeon2")
}
fn good(n: usize, b: &[u8]) -> bool { if n < 3 { save::decode::<Player>(b).is_some() } else { save::decode::<Options>(b).is_some() } }
pub fn load() -> [Option<Vec<u8>>; 4] { std::array::from_fn(|n| ["", ".bak"].iter().filter_map(|x| fs::read(dir().join(format!("{}{x}", NAME[n]))).ok()).find(|b| good(n, b))) }
pub fn store(n: usize, b: &[u8]) -> io::Result<()> { let d = dir(); fs::create_dir_all(&d)?; let (p, t) = (d.join(NAME[n]), d.join(format!("{}.tmp", NAME[n]))); { use io::Write; let mut f = fs::File::create(&t)?; f.write_all(b)?; f.sync_all()?; } if p.exists() { let _ = fs::rename(&p, d.join(format!("{}.bak", NAME[n]))); } fs::rename(t, p) }
pub fn delete(n: usize) { for x in ["", ".bak", ".tmp"] { let _ = fs::remove_file(dir().join(format!("{}{x}", NAME[n]))); } }

/// シナリオの置き場所。付属のものも、あとから加えたものも、ここにある .slsc がすべて
pub fn folder() -> PathBuf { dir().join("scenarios") }
/// 大きすぎるものは中身を読まずに空で返す(読めないファイルとして扱われる)
pub fn read_scenario(p: &Path) -> Vec<u8> { use io::Read; let mut b = vec![]; let ok = fs::File::open(p).and_then(|f| f.take(MAX_FILE as u64 + 1).read_to_end(&mut b)).is_ok(); if ok && b.len() <= MAX_FILE { b } else { vec![] } }
pub fn scenarios() -> Vec<(String, Vec<u8>)> {
    let Ok(d) = fs::read_dir(folder()) else { return vec![] }; let mut v: Vec<PathBuf> = d.flatten().map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case(EXT))).collect(); v.sort();
    v.iter().take(500).filter_map(|p| Some((p.file_name()?.to_str()?.to_string(), read_scenario(p)))).collect()
}
fn plain(n: &str) -> io::Result<PathBuf> { if Path::new(n).file_name().is_some_and(|f| f == n) { Ok(folder().join(n)) } else { Err(io::ErrorKind::InvalidInput.into()) } }
pub fn keep_scenario(n: &str, b: &[u8]) -> io::Result<()> { let p = plain(n)?; fs::create_dir_all(folder())?; let t = p.with_extension("tmp"); fs::write(&t, b)?; fs::rename(t, p) }
pub fn drop_scenario(n: &str) -> io::Result<()> { fs::remove_file(plain(n)?) }
