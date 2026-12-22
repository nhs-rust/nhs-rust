//! SplitMix64: small, and the same output on every platform and release.

pub(crate) struct Rng(u64);

impl Rng {
    /// A generator for item `index` of the stream named `stream`.
    pub(crate) fn new(seed: u64, stream: u64, index: u64) -> Self {
        let mut rng = Rng(seed);
        let a = rng.next() ^ stream;
        rng.0 = a;
        let b = rng.next() ^ index;
        Rng(b)
    }

    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`. `n` must not be zero.
    pub(crate) fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    pub(crate) fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
}
