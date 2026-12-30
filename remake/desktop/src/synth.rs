//! 音の合成。FM音源ふうの2オペレータ音色でMMLを鳴らし、効果音を重ねる。OSには触らない。
use slime_core::sound::{Seg, SES, SONGS};
use std::f32::consts::TAU;
#[derive(Clone, Copy, Debug)]
pub struct Note { pub at: f64, pub len: f64, pub key: i32, pub vol: i32, pub tone: u8 }
pub struct Song { pub name: &'static str, pub ch: Vec<Vec<Note>>, pub len: f64 }
/// MMLを秒単位の音符列にする。戻り値は(音符, 全体の秒数)
pub fn parse(src: &str) -> Result<(Vec<Note>, f64), String> {
    fn unroll(c: &[char], i: &mut usize, deep: bool) -> Result<Vec<char>, String> {
        let mut o = vec![]; while *i < c.len() { match c[*i] {
            '[' => { *i += 1; let b = unroll(c, i, true)?; let mut n = 0; while *i < c.len() && c[*i].is_ascii_digit() { n = n * 10 + c[*i] as usize - 48; *i += 1; } for _ in 0..n.max(1) { o.extend(&b); o.push(' '); } }
            ']' => { if !deep { return Err("]が余分".into()); } *i += 1; return Ok(o); } x => { o.push(x); *i += 1; } } }
        if deep { Err("]がない".into()) } else { Ok(o) }
    }
    let raw: Vec<char> = src.chars().collect(); let c = unroll(&raw, &mut 0, false)?; let mut i = 0; let mut v: Vec<Note> = vec![]; let (mut t, mut tempo, mut oct, mut l, mut vol, mut tone, mut tie) = (0f64, 120i32, 4, (4, 0), 10, 0u8, false);
    fn num(c: &[char], i: &mut usize) -> Option<i32> { let s = *i; let mut n = 0; while *i < c.len() && c[*i].is_ascii_digit() { n = n * 10 + c[*i] as i32 - 48; *i += 1; } (*i > s).then_some(n) }
    while i < c.len() { let x = c[i]; i += 1; match x {
        ' ' => {} 'T' => tempo = num(&c, &mut i).ok_or("T")?, 'O' => oct = num(&c, &mut i).ok_or("O")?, 'V' => vol = num(&c, &mut i).ok_or("V")?, '@' => tone = num(&c, &mut i).ok_or("@")? as u8, '<' => oct -= 1, '>' => oct += 1, '&' => tie = true,
        'L' => { let n = num(&c, &mut i).ok_or("L")?; let mut d = 0; while c.get(i) == Some(&'.') { d += 1; i += 1; } l = (n, d); }
        'A'..='G' | 'R' => { let mut k = [9, 11, 0, 2, 4, 5, 7][if x == 'R' { 0 } else { x as usize - 65 }]; while let Some(s) = c.get(i) { match s { '+' => k += 1, '-' => k -= 1, _ => break } i += 1; }
            let (n, mut d) = match num(&c, &mut i) { Some(n) => (n, 0), None => l }; while c.get(i) == Some(&'.') { d += 1; i += 1; } if n < 1 { return Err("音長0".into()); }
            let mut s = 240.0 / tempo as f64 / n as f64; let mut a = s; for _ in 0..d { a /= 2.0; s += a; } let key = oct * 12 + 12 + k;
            if x != 'R' { match v.last_mut() { Some(p) if tie && p.key == key => p.len += s, _ => v.push(Note { at: t, len: s, key, vol, tone }) } } tie = false; t += s; }
        _ => return Err(format!("知らない文字 {x}")) } }
    Ok((v, t))
}
/// 短い声は、いちばん長い声が終わるまで繰り返す
pub fn songs() -> Vec<Song> { SONGS.iter().map(|(n, ch)| { let mut v: Vec<(Vec<Note>, f64)> = ch.iter().map(|m| parse(m).unwrap_or_else(|e| { eprintln!("曲{n}: {e}"); (vec![], 0.0) })).collect(); let len = v.iter().fold(0f64, |a, x| a.max(x.1));
    for (c, l) in v.iter_mut() { if *l <= 0.0 { continue; } let k = (len / *l).round() as usize; let one = c.clone(); for i in 1..k { c.extend(one.iter().map(|x| Note { at: x.at + *l * i as f64, ..*x })); } } Song { name: n, ch: v.into_iter().map(|x| x.0).collect(), len } }).collect() }
struct Voice { n: Note, t: f32, a: f32, b: f32, pan: f32, r: u32, lp: f32 }
struct Tone { ratio: f32, idx: f32, idx_end: f32, idx_t: f32, att: f32, dec: f32, sus: f32, rel: f32, vib: f32, gain: f32 }
const TONES: [Tone; 6] = [
    Tone { ratio: 1.0, idx: 1.9, idx_end: 0.3, idx_t: 0.25, att: 0.004, dec: 0.9, sus: 0.12, rel: 0.12, vib: 0.0, gain: 1.0 }, // エレピ
    Tone { ratio: 1.0, idx: 0.6, idx_end: 1.3, idx_t: 0.10, att: 0.045, dec: 0.5, sus: 0.72, rel: 0.12, vib: 0.0025, gain: 0.8 }, // ホルン
    Tone { ratio: 3.5, idx: 1.7, idx_end: 0.1, idx_t: 0.45, att: 0.002, dec: 0.8, sus: 0.0, rel: 0.5, vib: 0.0, gain: 0.8 }, // ベル
    Tone { ratio: 0.5, idx: 1.8, idx_end: 0.5, idx_t: 0.12, att: 0.004, dec: 0.5, sus: 0.45, rel: 0.05, vib: 0.0, gain: 1.35 }, // ベース
    Tone { ratio: 2.0, idx: 0.7, idx_end: 0.4, idx_t: 0.8, att: 0.22, dec: 1.0, sus: 0.8, rel: 0.45, vib: 0.002, gain: 0.7 }, // パッド
    Tone { ratio: 1.0, idx: 2.6, idx_end: 1.5, idx_t: 0.15, att: 0.008, dec: 0.4, sus: 0.65, rel: 0.06, vib: 0.004, gain: 0.7 }, // リード
];
impl Voice {
    fn next(&mut self, dt: f32) -> Option<f32> {
        let v = (self.n.vol as f32 / 15.0).powi(2); let t = self.t; self.t += dt; self.r = self.r.wrapping_mul(1664525).wrapping_add(1013904223); let nz = (self.r >> 16) as f32 / 32768.0 - 1.0;
        if self.n.tone >= 6 { // 太鼓: 低い音ほど太い
            let o = self.n.key / 12 - 1; if o <= 2 { if t > 0.18 { return None; } self.a += TAU * (50.0 + 110.0 * (-t * 40.0).exp()) * dt; return Some(self.a.sin() * (-t * 18.0).exp() * v * 1.6); }
            let d = if o == 3 || o == 4 { 0.13 } else { 0.045 }; if t > d * 2.0 { return None; } self.lp += (nz - self.lp) * 0.5; return Some(if d > 0.1 { self.lp } else { nz - self.lp } * (-t * 4.0 / d).exp() * v * 0.9);
        }
        let p = &TONES[self.n.tone as usize]; let hold = (self.n.len as f32 - 0.012).max(0.03); let env = |t: f32| if t < p.att { t / p.att } else { p.sus + (1.0 - p.sus) * (-(t - p.att) * 3.0 / p.dec).exp() };
        let e = if t < hold { env(t) } else { let r = (t - hold) / p.rel; if r >= 1.0 { return None; } env(hold) * (1.0 - r) * (1.0 - r) };
        let f = 440.0 * 2f32.powf((self.n.key - 69) as f32 / 12.0) * (1.0 + p.vib * (t * 34.0).sin() * (t * 2.5).min(1.0)); self.a = (self.a + TAU * f * dt) % TAU; self.b = (self.b + TAU * f * p.ratio * dt) % (TAU * 2.0);
        let ix = p.idx_end + (p.idx - p.idx_end) * (-t / p.idx_t).exp(); Some((self.a + ix * self.b.sin()).sin() * e * v * p.gain)
    }
}
struct Fx { seg: Seg, t: f32, ph: f32, r: u32, hold: f32 }
impl Fx { fn next(&mut self, dt: f32) -> Option<f32> {
    let (st, ln, f0, f1, w, vol) = self.seg; let t = self.t - st as f32 / 1000.0; self.t += dt; if t < 0.0 { return Some(0.0); } let l = ln as f32 / 1000.0; if t >= l { return None; } let k = t / l; let f = f0 as f32 * (f1 as f32 / f0 as f32).powf(k); self.ph += f * dt;
    let e = (t * 400.0).min(1.0) * if w == 3 { (-k * 4.0).exp() } else { 1.0 } * (1.0 - k).powf(0.7);
    Some(match w { 0 => (self.ph * TAU).sin(), 1 => if self.ph.fract() < 0.5 { 0.6 } else { -0.6 }, 2 => { if self.ph >= 0.5 { self.ph -= 0.5; self.r = self.r.wrapping_mul(1664525).wrapping_add(1013904223); self.hold = (self.r >> 16) as f32 / 32768.0 - 1.0; } self.hold } _ => (self.ph * TAU + 2.0 * (-k * 5.0).exp() * (self.ph * TAU * 3.5).sin()).sin() } * e * (vol as f32 / 15.0) * 0.8)
} }
pub enum Cmd { Song(&'static str), Se(&'static str), Vol(u8, u8) }
pub struct Synth { rate: f32, songs: Vec<Song>, cur: Option<usize>, want: Option<usize>, fade: f32, t: f64, pos: Vec<usize>, v: Vec<Voice>, fx: Vec<Fx>, bgm: f32, se: f32, echo: Vec<[f32; 2]>, ep: usize }
impl Synth {
    pub fn new(rate: u32) -> Self { Synth { rate: rate as f32, songs: songs(), cur: None, want: None, fade: 1.0, t: 0.0, pos: vec![], v: vec![], fx: vec![], bgm: 0.7, se: 0.8, echo: vec![[0.0; 2]; (rate as usize * 23 / 100).max(1)], ep: 0 } }
    pub fn cmd(&mut self, c: Cmd) { match c { Cmd::Song(n) => self.want = self.songs.iter().position(|s| s.name == n), Cmd::Se(n) => if let Some((_, l)) = SES.iter().find(|s| s.0 == n) { if self.fx.len() < 24 { self.fx.extend(l.iter().map(|s| Fx { seg: *s, t: 0.0, ph: 0.0, r: 12345, hold: 0.0 })); } } Cmd::Vol(b, s) => { self.bgm = b as f32 / 10.0; self.se = s as f32 / 10.0; } } }
    pub fn next(&mut self) -> [f32; 2] {
        let dt = 1.0 / self.rate; if self.want != self.cur { self.fade -= dt * 4.0; if self.cur.is_none() || self.fade <= 0.0 { self.cur = self.want; self.fade = 1.0; self.t = 0.0; self.v.clear(); self.pos = vec![0; self.cur.map_or(0, |c| self.songs[c].ch.len())]; } }
        if let Some(c) = self.cur { let s = &self.songs[c]; for (k, ch) in s.ch.iter().enumerate() { while let Some(n) = ch.get(self.pos[k]).filter(|n| n.at <= self.t) { self.pos[k] += 1; self.v.push(Voice { n: *n, t: 0.0, a: 0.0, b: 0.0, pan: [0.5, 0.36, 0.5, 0.68, 0.42][k.min(4)], r: 777 + self.pos[k] as u32, lp: 0.0 }); } } self.t += dt as f64; if self.t >= s.len { self.t -= s.len; self.pos.fill(0); } }
        let mut o = [0f32; 2]; self.v.retain_mut(|v| match v.next(dt) { Some(x) => { o[0] += x * (1.0 - v.pan); o[1] += x * v.pan; true } None => false });
        let e = self.echo[self.ep]; self.echo[self.ep] = [o[1] + e[1] * 0.3, o[0] + e[0] * 0.3]; self.ep = (self.ep + 1) % self.echo.len();
        let g = self.bgm * self.bgm * self.fade * 0.62; let mut f = 0.0; self.fx.retain_mut(|x| match x.next(dt) { Some(y) => { f += y; true } None => false }); f *= self.se * self.se * 0.5;
        [0, 1].map(|k| { let x = (o[k] + e[k] * 0.22) * g + f; x / (1.0 + x.abs() * 0.35) })
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn 曲はすべて読めて各声の長さがそろう() { let mut bad = vec![]; for (n, ch) in SONGS { let l: Vec<f64> = ch.iter().map(|m| parse(m).unwrap_or_else(|e| panic!("{n}: {e}")).1).collect(); let m = l.iter().cloned().fold(0.0, f64::max); for (k, x) in l.iter().enumerate() { if (m / x - (m / x).round()).abs() > 0.001 { let t: f64 = ch[0][1..].split(' ').next().unwrap().parse().unwrap(); bad.push(format!("{n} 声{k}: {}拍 / 最長{}拍", x * t / 60.0, m * t / 60.0)); } } } assert!(bad.is_empty(), "\n{}", bad.join("\n")); }
    #[test] fn 音が割れず無音でもない() { for (n, _) in SONGS { let mut s = Synth::new(22050); s.cmd(Cmd::Vol(10, 10)); s.cmd(Cmd::Song(n)); let (mut p, mut e) = (0f32, 0f64); for _ in 0..22050 * 40 { let x = s.next(); p = p.max(x[0].abs()).max(x[1].abs()); e += (x[0] * x[0]) as f64; } let r = (e / (22050.0 * 40.0)).sqrt(); println!("{n}: 最大{p:.2} 実効{r:.3}"); assert!(p < 1.0 && r > 0.01, "{n} {p} {r}"); } for (n, _) in SES { let mut s = Synth::new(22050); s.cmd(Cmd::Vol(0, 10)); s.cmd(Cmd::Se(n)); let mut p = 0f32; for _ in 0..22050 * 2 { p = p.max(s.next()[0].abs()); } assert!(p > 0.005 && p < 1.0, "{n} {p}"); assert!(s.fx.is_empty(), "{n}が鳴り終わらない"); } }
}
