//! 依存なしの小さなバイナリ保存。構造体は bin_struct! で定義すると自動で読み書きできる。
use alloc::{string::String, vec::Vec};
pub struct Rd<'a>(pub &'a [u8]);
impl<'a> Rd<'a> {
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> { if self.0.len() < n { return None; } let (a, b) = self.0.split_at(n); self.0 = b; Some(a) }
}
pub trait Bin: Sized { fn w(&self, o: &mut Vec<u8>); fn r(i: &mut Rd) -> Option<Self>; }
macro_rules! num { ($($t:ty),*) => { $(impl Bin for $t {
    fn w(&self, o: &mut Vec<u8>) { o.extend_from_slice(&self.to_le_bytes()); }
    fn r(i: &mut Rd) -> Option<Self> { i.take(core::mem::size_of::<$t>())?.try_into().ok().map(<$t>::from_le_bytes) }
})* } }
num!(u8, u16, u32, i32);
impl Bin for bool { fn w(&self, o: &mut Vec<u8>) { o.push(*self as u8) } fn r(i: &mut Rd) -> Option<Self> { Some(u8::r(i)? != 0) } }
impl Bin for usize { fn w(&self, o: &mut Vec<u8>) { (*self as u32).w(o) } fn r(i: &mut Rd) -> Option<Self> { Some(u32::r(i)? as usize) } }
impl Bin for String {
    fn w(&self, o: &mut Vec<u8>) { (self.len() as u16).w(o); o.extend_from_slice(self.as_bytes()); }
    fn r(i: &mut Rd) -> Option<Self> { let n = u16::r(i)? as usize; String::from_utf8(i.take(n)?.to_vec()).ok() }
}
impl<T: Bin> Bin for Vec<T> {
    fn w(&self, o: &mut Vec<u8>) { (self.len() as u16).w(o); for x in self { x.w(o); } }
    fn r(i: &mut Rd) -> Option<Self> { let n = u16::r(i)?; (0..n).map(|_| T::r(i)).collect() }
}
impl<T: Bin> Bin for Option<T> {
    fn w(&self, o: &mut Vec<u8>) { match self { None => o.push(0), Some(x) => { o.push(1); x.w(o) } } }
    fn r(i: &mut Rd) -> Option<Self> { Some(if u8::r(i)? == 0 { None } else { Some(T::r(i)?) }) }
}
impl<A: Bin, B: Bin> Bin for (A, B) { fn w(&self, o: &mut Vec<u8>) { self.0.w(o); self.1.w(o) } fn r(i: &mut Rd) -> Option<Self> { Some((A::r(i)?, B::r(i)?)) } }
impl<T: Bin, const N: usize> Bin for [T; N] {
    fn w(&self, o: &mut Vec<u8>) { for x in self { x.w(o); } }
    fn r(i: &mut Rd) -> Option<Self> { let v: Option<Vec<T>> = (0..N).map(|_| T::r(i)).collect(); v?.try_into().ok() }
}
#[macro_export]
macro_rules! bin_struct { ($(#[$a:meta])* $n:ident { $($(#[$fa:meta])* $f:ident : $t:ty),* $(,)? }) => {
    $(#[$a])* #[derive(Clone, Debug)] pub struct $n { $($(#[$fa])* pub $f: $t),* }
    impl $crate::save::Bin for $n {
        fn w(&self, o: &mut alloc::vec::Vec<u8>) { $($crate::save::Bin::w(&self.$f, o);)* }
        fn r(i: &mut $crate::save::Rd) -> Option<Self> { Some($n { $($f: <$t as $crate::save::Bin>::r(i)?),* }) }
    }
} }

const MAGIC: &[u8; 4] = b"SLD2";
/// 2: 記録の最後にシナリオの分(player の ex)が付いた。1も読める
pub const VERSION: u16 = 2;
pub fn sum(b: &[u8]) -> u32 { b.iter().fold(0x811c_9dc5u32, |h, x| (h ^ *x as u32).wrapping_mul(0x0100_0193)) }
pub fn encode<T: Bin>(v: &T) -> Vec<u8> {
    let mut b = Vec::new(); v.w(&mut b);
    let mut o = Vec::from(&MAGIC[..]); VERSION.w(&mut o); sum(&b).w(&mut o); o.extend(b); o
}
/// 壊れたファイルや知らない版なら None
pub fn decode<T: Bin>(d: &[u8]) -> Option<T> {
    let mut r = Rd(d);
    if r.take(4)? != MAGIC || !(1..=VERSION).contains(&u16::r(&mut r)?) { return None; }
    let s = u32::r(&mut r)?; if sum(r.0) != s { return None; }
    let v = T::r(&mut r)?; if r.0.is_empty() { Some(v) } else { None }
}
