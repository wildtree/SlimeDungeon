//! 記録ファイル。一度別名で書いてから入れ替え、前回分を .bak に残す。
use slime_core::{player::Player, save, ui::Options}; use std::{fs, io, path::PathBuf};
const NAME: [&str; 4] = ["slot1.sav", "slot2.sav", "slot3.sav", "options.dat"];
fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("SLIME_DUNGEON_DATA") { return d.into(); } let e = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let b = if cfg!(windows) { e("APPDATA") } else if cfg!(target_os = "macos") { e("HOME").map(|h| h.join("Library/Application Support")) } else { e("XDG_DATA_HOME").or_else(|| e("HOME").map(|h| h.join(".local/share"))) }; b.unwrap_or_else(|| ".".into()).join("WildTreeJP").join("SlimeDungeon2")
}
fn good(n: usize, b: &[u8]) -> bool { if n < 3 { save::decode::<Player>(b).is_some() } else { save::decode::<Options>(b).is_some() } }
pub fn load() -> [Option<Vec<u8>>; 4] { std::array::from_fn(|n| ["", ".bak"].iter().filter_map(|x| fs::read(dir().join(format!("{}{x}", NAME[n]))).ok()).find(|b| good(n, b))) }
pub fn store(n: usize, b: &[u8]) -> io::Result<()> { let d = dir(); fs::create_dir_all(&d)?; let (p, t) = (d.join(NAME[n]), d.join(format!("{}.tmp", NAME[n]))); { use io::Write; let mut f = fs::File::create(&t)?; f.write_all(b)?; f.sync_all()?; } if p.exists() { let _ = fs::rename(&p, d.join(format!("{}.bak", NAME[n]))); } fs::rename(t, p) }
pub fn delete(n: usize) { for x in ["", ".bak", ".tmp"] { let _ = fs::remove_file(dir().join(format!("{}{x}", NAME[n]))); } }
