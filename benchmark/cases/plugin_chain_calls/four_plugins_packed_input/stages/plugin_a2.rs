//! Use a flag and a threshold to adjust the result from the next plugin.
pub struct State {
    threshold: u64,
    multiplier: u64,
}

impl State {
    pub fn new(seed: u64) -> Self {
        Self {
            threshold: 5_000 + (seed & 31) * 100,
            multiplier: 3 + (seed & 3),
        }
    }

    #[inline]
    pub fn call(&self, input: u64, call_next: impl FnOnce(u64) -> u64) -> u64 {
        let magnitude = ((input >> 32) & 0xffff) * 10;
        let excess = magnitude.saturating_sub(self.threshold);
        let adjustment = if input & (1 << 48) == 0 || excess == 0 {
            0
        } else {
            30 + excess.min(100_000) * self.multiplier / 1_000
                + excess.saturating_sub(100_000) * (self.multiplier + 2) / 1_000
        };
        call_next(input) + adjustment
    }
}
