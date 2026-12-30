/// xorshift32。どの機械でも同じ列になる整数だけの乱数。
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn new(seed: u32) -> Self { Rng(if seed == 0 { 0x1234_5678 } else { seed }) }
    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x; x
    }
    /// 0..n
    pub fn below(&mut self, n: i32) -> i32 { if n <= 0 { 0 } else { ((self.next() >> 8) % n as u32) as i32 } }
    /// a..=b
    pub fn range(&mut self, a: i32, b: i32) -> i32 { a + self.below(b - a + 1) }
    pub fn pct(&mut self, p: i32) -> bool { self.below(100) < p }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { let i = self.below(v.len() as i32); &v[i as usize] }
    /// 重みつき抽選
    pub fn weighted(&mut self, w: &[i32]) -> usize {
        let mut r = self.below(w.iter().sum());
        for (i, x) in w.iter().enumerate() { if r < *x { return i; } r -= x; }
        0
    }
}
