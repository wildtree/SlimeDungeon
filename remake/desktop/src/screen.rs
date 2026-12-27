//! 640x400を窓いっぱいに。整数倍ならくっきり、半端な倍率では境目の1点だけを混ぜて太さのむらを防ぐ。
const W: usize = slime_core::gfx::W as usize; const H: usize = slime_core::gfx::H as usize;
#[derive(Default)]
pub struct Scaler { size: (usize, usize), x: Vec<(usize, usize, u32)>, y: Vec<(usize, usize, u32)>, a: Vec<u32>, b: Vec<u32> }
fn table(n: usize, src: usize) -> Vec<(usize, usize, u32)> { (0..n).map(|i| { let l = i * src; let r = l + src; let (p, q) = (l / n, ((r - 1) / n).min(src - 1)); if p == q { (p, p, 0) } else { (p, q, ((r - q * n).min(src) * 256 / src) as u32) } }).collect() }
fn mix(a: u32, b: u32, w: u32) -> u32 { if w == 0 || a == b { return a; } let m = |s: u32| (((a >> s & 255) * (256 - w) + (b >> s & 255) * w) >> 8) << s; m(16) | m(8) | m(0) }
impl Scaler {
    pub fn draw(&mut self, px: &[u8], pal: &[u16; 16], out: &mut [u32], w: usize, h: usize) {
        let (dw, dh) = if w * H <= h * W { (w, (w * H / W).max(1)) } else { ((h * W / H).max(1), h) }; if self.size != (dw, dh) { self.size = (dw, dh); self.x = table(dw, W); self.y = table(dh, H); }
        let c: Vec<u32> = pal.iter().map(|p| { let p = *p as u32; (p >> 8 & 15) * 0x110000 | (p >> 4 & 15) * 0x1100 | (p & 15) * 0x11 }).collect(); let (ox, oy) = ((w - dw) / 2, (h - dh) / 2); out.fill(0);
        let row = |y: usize, v: &mut Vec<u32>, x: &[(usize, usize, u32)]| { let r = &px[y * W..][..W]; v.clear(); v.extend(x.iter().map(|(p, q, k)| mix(c[r[*p] as usize], c[r[*q] as usize], *k))); }; let (mut ra, mut rb) = (usize::MAX, usize::MAX);
        for (j, (p, q, k)) in self.y.iter().enumerate() { if ra != *p { if rb == *p { std::mem::swap(&mut self.a, &mut self.b); std::mem::swap(&mut ra, &mut rb); } else { row(*p, &mut self.a, &self.x); ra = *p; } } let o = &mut out[(oy + j) * w + ox..][..dw]; if *k == 0 { o.copy_from_slice(&self.a); } else { if rb != *q { row(*q, &mut self.b, &self.x); rb = *q; } for i in 0..dw { o[i] = mix(self.a[i], self.b[i], *k); } } }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn 整数倍は混ざらず端まで届く() { let mut s = Scaler::default(); let mut p = vec![0u8; W * H]; for (i, v) in p.iter_mut().enumerate() { *v = ((i % W + i / W) % 2) as u8 * 15; } let mut pal = [0u16; 16]; pal[15] = 0xfff; for (w, h) in [(1280, 800), (640, 400), (1920, 1200), (1920, 1080), (333, 777), (320, 200), (1, 1)] { let mut o = vec![7; w * h]; s.draw(&p, &pal, &mut o, w, h); if w % 640 == 0 && w * 5 == h * 8 { assert!(o.iter().all(|c| *c == 0 || *c == 0xffffff)); assert_eq!(o[w * h - 1], if (W + H) % 2 == 0 { 0 } else { 0xffffff }); } } }
}
