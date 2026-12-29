//! Windowsのexeに絵(packaging/icons/slimedungeon.ico)と版の情報を入れる。
//! 資源ファイル(.res)は簡単な形なので、ここで直接書いてリンカに渡す。ほかの機種では何もしない。
use std::{env, fs, path::Path};
fn w16(v: &mut Vec<u8>, x: u16) { v.extend(x.to_le_bytes()); }
fn w32(v: &mut Vec<u8>, x: u32) { v.extend(x.to_le_bytes()); }
fn pad(v: &mut Vec<u8>) { while v.len() % 4 != 0 { v.push(0); } }
fn text(v: &mut Vec<u8>, s: &str) { for c in s.encode_utf16().chain([0]) { w16(v, c); } }
/// 資源をひとつ書き足す(種類と番号は数値だけ)
fn entry(o: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    w32(o, data.len() as u32); w32(o, 32); for x in [0xffff, kind, 0xffff, id] { w16(o, x); }
    w32(o, 0); w16(o, if kind == 0 { 0 } else { 0x1010 }); w16(o, if kind == 16 { 0x411 } else { 0 }); w32(o, 0); w32(o, 0); o.extend(data); pad(o);
}
/// VERSIONINFOの節。nは中身の長さ(文字なら文字数)
fn node(key: &str, is_text: bool, value: &[u8], kids: &[Vec<u8>]) -> Vec<u8> {
    let mut v = vec![0; 6]; text(&mut v, key); pad(&mut v); v.extend(value); for k in kids { pad(&mut v); v.extend(k); }
    let n = if is_text { value.len() / 2 } else { value.len() } as u16; let l = v.len() as u16; v[0..2].copy_from_slice(&l.to_le_bytes()); v[2..4].copy_from_slice(&n.to_le_bytes()); v[4..6].copy_from_slice(&(is_text as u16).to_le_bytes()); v
}
fn version(ver: &str) -> Vec<u8> {
    let mut n = ver.split(['.', '-']).filter_map(|s| s.parse::<u32>().ok()).chain([0; 4]); let mut n = || n.next().unwrap(); let (a, b) = (n() << 16 | n(), n() << 16);
    let mut f = vec![]; for x in [0xfeef04bd, 0x10000, a, b, a, b, 0x3f, 0, 0x40004, 1, 0, 0, 0] { w32(&mut f, x); }
    let s: Vec<_> = [("CompanyName", "WildTreeJP"), ("FileDescription", "スライムダンジョン"), ("FileVersion", ver), ("InternalName", "slime_dungeon"), ("OriginalFilename", "slime_dungeon.exe"), ("ProductName", "スライムダンジョン"), ("ProductVersion", ver)].iter().map(|(k, x)| { let mut t = vec![]; text(&mut t, x); node(k, true, &t, &[]) }).collect();
    let tr = [0x11, 0x04, 0xb0, 0x04]; node("VS_VERSION_INFO", false, &f, &[node("StringFileInfo", true, &[], &[node("041104B0", true, &[], &s)]), node("VarFileInfo", true, &[], &[node("Translation", false, &tr, &[])])])
}
fn main() {
    let ico = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../packaging/icons/slimedungeon.ico"); println!("cargo:rerun-if-changed={}", ico.display()); println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") { return; }
    let b = fs::read(&ico).expect("slimedungeon.ico がありません(tools/gen_icons.py で作れます)"); let mut o = vec![]; entry(&mut o, 0, 0, &[]);
    let n = u16::from_le_bytes([b[4], b[5]]); let mut g = b[..6].to_vec();
    for i in 0..n { let e = &b[6 + i as usize * 16..][..16]; let at = |k: usize| u32::from_le_bytes(e[k..k + 4].try_into().unwrap()) as usize; entry(&mut o, 3, i + 1, &b[at(12)..][..at(8)]); g.extend(&e[..12]); w16(&mut g, i + 1); }
    entry(&mut o, 14, 1, &g); entry(&mut o, 16, 1, &version(&env::var("CARGO_PKG_VERSION").unwrap()));
    let p = Path::new(&env::var("OUT_DIR").unwrap()).join("app.res"); fs::write(&p, o).unwrap(); println!("cargo:rustc-link-arg-bins={}", p.display());
}
