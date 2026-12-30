//! 640x400・16色(4096色中)のインデックス画面と、文字・絵の描画。
use alloc::{string::String, vec, vec::Vec};
pub const W: i32 = 640; pub const H: i32 = 400; pub const CLEAR: u8 = 16;
static GFX: &[u8] = include_bytes!("../assets/gfx.bin");
static F16: &[u8] = include_bytes!("../assets/font16.bin");
static F12: &[u8] = include_bytes!("../assets/font12.bin");
fn u16at(b: &[u8], o: usize) -> usize { b[o] as usize | (b[o + 1] as usize) << 8 }
pub struct Img { pub w: i32, pub h: i32, pub pic: bool, pub data: &'static [u8] }
pub fn img(name: &str) -> Option<Img> {
    let n = u16at(GFX, 0); let (mut lo, mut hi) = (0, n); let base = 2 + n * 21;
    while lo < hi { let m = (lo + hi) / 2; let e = &GFX[2 + m * 21..2 + m * 21 + 21]; let l = e[..12].iter().position(|c| *c == 0).unwrap_or(12);
        match e[..l].cmp(name.as_bytes()) { core::cmp::Ordering::Less => lo = m + 1, core::cmp::Ordering::Greater => hi = m,
            _ => { let (w, h) = (u16at(e, 12), u16at(e, 14)); let pic = e[16] == 1; let off = base + (u16at(e, 17) | u16at(e, 19) << 16); let len = if pic { 48 + w * h / 2 } else { w * h }; return Some(Img { w: w as i32, h: h as i32, pic, data: &GFX[off..off + len] }); } } }
    None
}
fn glyph(f: &'static [u8], h: usize, c: char) -> (&'static [u8], i32) {
    let n = u16at(f, 0); let u = c as u32; if (32..127).contains(&u) { let o = 4 + (u as usize - 32) * h; return (&f[o..o + h], h as i32 / 2); }
    let tb = 4 + 95 * h; let (mut lo, mut hi) = (0, n);
    while lo < hi { let m = (lo + hi) / 2; let k = u16at(f, tb + m * 2) as u32; if k == u { let o = tb + n * 2 + m * h * 2; return (&f[o..o + h * 2], h as i32); } if k < u { lo = m + 1 } else { hi = m } }
    if c == '〓' { (&f[..0], h as i32) } else { glyph(f, h, '〓') }
}
pub fn has_glyph(c: char) -> bool { (32..127).contains(&(c as u32)) || { let n = u16at(F16, 0); (0..n).any(|i| u16at(F16, 4 + 95 * 16 + i * 2) as u32 == c as u32) } }
pub fn tw(s: &str) -> i32 { s.chars().map(|c| if (c as u32) < 127 { 8 } else { 16 }).sum() }
pub fn tw12(s: &str) -> i32 { s.chars().map(|c| if (c as u32) < 127 { 6 } else { 12 }).sum() }
/// 半角n文字で折り返す。行頭禁則つき。空白は改行の候補
pub fn wrap(s: &str, n: i32) -> Vec<String> {
    let mut v = vec![]; let mut l = String::new(); let mut c = 0;
    for ch in s.chars() { let k = if (ch as u32) < 127 { 1 } else { 2 };
        if ch == '\n' { v.push(core::mem::take(&mut l)); c = 0; continue; }
        if c + k > n && !matches!(ch, '。' | '、' | '！' | '？' | '」' | '…' | 'ー' | ')' | 'っ' | '%') { v.push(core::mem::take(&mut l)); c = 0; if ch == ' ' { continue; } }
        l.push(ch); c += k; }
    if !l.is_empty() { v.push(l); } v
}
pub struct Frame { pub px: Vec<u8>, pub pal: [u16; 16] }
impl Default for Frame { fn default() -> Self { Self::new() } }
impl Frame {
    pub fn new() -> Self { Frame { px: vec![0; (W * H) as usize], pal: [0; 16] } }
    pub fn master(&mut self) { let m = crate::data::MASTER_PAL; for i in 0..16 { self.pal[i] = (m[i * 3] as u16) << 8 | (m[i * 3 + 1] as u16) << 4 | m[i * 3 + 2] as u16; } }
    pub fn env(&mut self, e: [u16; 3]) { self.master(); for (i, c) in crate::data::ENV_IDX.iter().zip(e) { self.pal[*i] = c; } }
    pub fn set(&mut self, x: i32, y: i32, c: u8) { if (0..W).contains(&x) && (0..H).contains(&y) { self.px[(y * W + x) as usize] = c; } }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) { let (x0, x1) = (x.clamp(0, W), (x + w).clamp(0, W)); if x0 >= x1 { return; } for j in y.max(0)..(y + h).min(H) { self.px[(j * W + x0) as usize..(j * W + x1) as usize].fill(c); } }
    pub fn clear(&mut self, c: u8) { self.px.fill(c); }
    /// 市松に色を置いて暗くする
    pub fn shade(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) { for j in y..y + h { for i in x..x + w { if (i + j) & 1 == 0 { self.set(i, j, c); } } } }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) { self.rect(x + 1, y, w - 2, 1, c); self.rect(x + 1, y + h - 1, w - 2, 1, c); self.rect(x, y + 1, 1, h - 2, c); self.rect(x + w - 1, y + 1, 1, h - 2, c); }
    pub fn win(&mut self, x: i32, y: i32, w: i32, h: i32) { self.rect(x + 1, y + 1, w - 2, h - 2, 1); self.frame(x, y, w, h, 0); self.frame(x + 1, y + 1, w - 2, h - 2, 4); self.frame(x + 3, y + 3, w - 6, h - 6, 2); }
    pub fn title(&mut self, x: i32, y: i32, s: &str) { let w = tw(s) + 16; self.rect(x, y, w, 18, 1); self.frame(x, y, w, 18, 8); self.text(x + 8, y + 1, s, 8); }
    fn glyphs(&mut self, f: &'static [u8], h: i32, x: i32, y: i32, s: &str, c: u8) -> i32 {
        let mut x = x; for ch in s.chars() { let (g, w) = glyph(f, h as usize, ch); let full = w == h;
            for r in 0..h as usize { let b = if g.is_empty() { 0 } else if full { (g[r * 2] as u32) << 8 | g[r * 2 + 1] as u32 } else { (g[r] as u32) << 8 }; if b == 0 { continue; } for k in 0..w { if b >> (15 - k) & 1 == 1 { self.set(x + k, y + r as i32, c); } } } x += w; } x
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u8) -> i32 { self.glyphs(F16, 16, x, y, s, c) }
    pub fn text12(&mut self, x: i32, y: i32, s: &str, c: u8) -> i32 { self.glyphs(F12, 12, x, y, s, c) }
    /// 縁どり文字
    pub fn text_o(&mut self, x: i32, y: i32, s: &str, c: u8) { for (a, b) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)] { self.text(x + a, y + b, s, 0); } self.text(x, y, s, c); }
    pub fn text_r(&mut self, x: i32, y: i32, s: &str, c: u8) { self.text(x - tw(s), y, s, c); }
    pub fn text_c(&mut self, x: i32, y: i32, s: &str, c: u8) { self.text(x - tw(s) / 2, y, s, c); }
    pub fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, v: i32, m: i32, c: u8) { self.rect(x, y, w, h, 0); self.frame(x, y, w, h, 2); let k = if m > 0 { ((w - 2) as i64 * v.clamp(0, m) as i64 / m as i64) as i32 } else { 0 }; self.rect(x + 1, y + 1, if v > 0 { k.max(1) } else { 0 }, h - 2, c); }
    /// 一枚絵。パレットもその絵のものにする
    pub fn pic(&mut self, name: &str, x: i32, y: i32, pal: bool) {
        let Some(i) = img(name) else { return }; if pal { for k in 0..16 { self.pal[k] = (i.data[k * 3] as u16) << 8 | (i.data[k * 3 + 1] as u16) << 4 | i.data[k * 3 + 2] as u16; } }
        let d = &i.data[48..]; for r in 0..i.h { for c in 0..i.w { let b = d[((r * i.w + c) / 2) as usize]; self.set(x + c, y + r, if c & 1 == 0 { b >> 4 } else { b & 15 }); } }
    }
    pub fn spr(&mut self, name: &str, x: i32, y: i32) { self.spr_ex(name, x, y, None, 0); }
    /// flash: 全体を一色に / squash: 下をそろえたまま縦に縮める(+)・伸ばす(-)ドット数
    pub fn spr_ex(&mut self, name: &str, x: i32, y: i32, flash: Option<u8>, squash: i32) {
        let Some(i) = img(name) else { return }; let nh = i.h - squash; if nh <= 0 { return; }
        for r in 0..nh { let sr = r * i.h / nh; for c in 0..i.w { let p = i.data[(sr * i.w + c) as usize]; if p < CLEAR { self.set(x + c, y + squash + r, flash.unwrap_or(p)); } } }
    }
    /// 2倍に広げて描く(決闘の大きな相手)。melt: 溶けて消える演出(0..16)
    pub fn spr_big(&mut self, name: &str, x: i32, y: i32, flash: Option<u8>, squash: i32, melt: i32) {
        const B: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
        let Some(i) = img(name) else { return }; let h = i.h * 2; let nh = if melt > 0 { h * (20 - melt) / 20 } else { h - squash }.max(2);
        for r in 0..nh { let sr = r * i.h / nh; for c in 0..i.w * 2 { if melt > 0 && B[((r & 3) * 4 + (c & 3)) as usize] < melt { continue; } let p = i.data[(sr * i.w + c / 2) as usize]; if p < CLEAR { self.set(x + c, y + h - nh + r, flash.unwrap_or(p)); } } }
    }
    /// 溶けて消える演出(0..16)
    pub fn spr_melt(&mut self, name: &str, x: i32, y: i32, t: i32) {
        const B: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
        let Some(i) = img(name) else { return }; let nh = (i.h * (20 - t) / 20).max(2);
        for r in 0..nh { for c in 0..i.w { if B[((r & 3) * 4 + (c & 3)) as usize] < t { continue; } let p = i.data[(r * i.h / nh * i.w + c) as usize]; if p < CLEAR { self.set(x + c, y + i.h - nh + r, p); } } }
    }
}
