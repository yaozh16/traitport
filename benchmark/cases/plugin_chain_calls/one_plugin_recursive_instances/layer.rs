//! Each instance owns one layer and optionally calls a child.

/// The two input words are a base value and a factor.
pub type Input = [u64; 2];

pub struct Layer<Child> {
    child: Option<Child>,
    scale: u64,
    attenuation: u64,
}

impl<Child> Layer<Child> {
    pub fn new(depth: u32, seed: u64, create: impl FnOnce(u32, u64) -> Child) -> Self {
        // SplitMix64 derives repeatable parameters for each layer.
        let next_seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut bits = (next_seed ^ (next_seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        bits ^= bits >> 31;
        Self {
            child: (depth > 1).then(|| create(depth - 1, next_seed)),
            scale: 1 + (bits & 15),
            attenuation: (bits >> 4) & 7,
        }
    }

    #[inline]
    pub fn call(&self, input: &Input, call_child: impl FnOnce(&Child, &Input) -> u64) -> u64 {
        let child_result = match &self.child {
            Some(child) => call_child(child, input),
            None => input[0],
        };
        // Adjust the child result with this layer's coefficients.
        child_result - (child_result >> 8) * self.attenuation + input[1] * self.scale
    }
}
