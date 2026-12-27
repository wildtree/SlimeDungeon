//! 音の出口(cpal)。装置がなければ黙って無音で動く。
use crate::synth::{Cmd, Synth}; use cpal::{traits::*, FromSample, SampleFormat, SizedSample}; use std::sync::mpsc::*;
pub struct Audio { tx: Option<Sender<Cmd>>, _s: Option<cpal::Stream>, song: &'static str, vol: (u8, u8) }
fn open<T: SizedSample + FromSample<f32>>(d: &cpal::Device, c: &cpal::StreamConfig, rx: Receiver<Cmd>) -> Option<cpal::Stream> { let n = c.channels as usize; let mut s = Synth::new(c.sample_rate.0); d.build_output_stream(c, move |o: &mut [T], _: &_| { while let Ok(c) = rx.try_recv() { s.cmd(c); } for f in o.chunks_mut(n) { let v = s.next(); if n == 1 { f[0] = T::from_sample((v[0] + v[1]) / 2.0); } else { for (k, x) in f.iter_mut().enumerate() { *x = T::from_sample(if k < 2 { v[k] } else { 0.0 }); } } } }, |e| eprintln!("音: {e}"), None).ok() }
impl Audio {
    pub fn new() -> Self { let (tx, rx) = channel(); let s = (|| { let d = cpal::default_host().default_output_device()?; let c = d.default_output_config().ok()?; let k = c.config(); let s = match c.sample_format() { SampleFormat::F32 => open::<f32>(&d, &k, rx), SampleFormat::I16 => open::<i16>(&d, &k, rx), SampleFormat::U16 => open::<u16>(&d, &k, rx), SampleFormat::I32 => open::<i32>(&d, &k, rx), _ => None }?; s.play().ok()?; Some(s) })(); if s.is_none() { eprintln!("音の装置が使えないので無音で動きます"); } Audio { tx: s.is_some().then_some(tx), _s: s, song: "", vol: (255, 255) } }
    fn send(&self, c: Cmd) { if let Some(t) = &self.tx { let _ = t.send(c); } }
    pub fn song(&mut self, n: &'static str) { if self.song != n { self.song = n; self.send(Cmd::Song(n)); } }
    pub fn se(&self, n: &'static str) { self.send(Cmd::Se(n)); }
    pub fn vol(&mut self, b: u8, s: u8) { if self.vol != (b, s) { self.vol = (b, s); self.send(Cmd::Vol(b, s)); } }
}
