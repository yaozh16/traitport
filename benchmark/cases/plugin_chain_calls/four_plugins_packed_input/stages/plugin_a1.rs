//! Add a fixed offset to the result from the next plugin.
pub struct State(u64);

impl State {
    pub fn new(seed: u64) -> Self {
        Self(25 + (seed & 15))
    }

    #[inline]
    pub fn call(&self, input: u64, call_next: impl FnOnce(u64) -> u64) -> u64 {
        call_next(input) + self.0
    }
}
