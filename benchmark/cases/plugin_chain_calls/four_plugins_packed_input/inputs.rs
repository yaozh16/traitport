//! Generate packed inputs and use each result to select the next input.
const COUNT: usize = 256;

pub fn samples(seed: u64) -> [u64; COUNT] {
    let mut state = seed;
    std::array::from_fn(|_| {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut bits = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        bits ^ (bits >> 31)
    })
}

#[inline]
pub fn call_batch(inputs: &[u64; COUNT], iterations: u64, mut call: impl FnMut(u64) -> u64) -> u64 {
    let mut previous_result = 0u64;
    let mut total = 0u64;
    for i in 0..iterations {
        let index = i.wrapping_add(previous_result) as usize % inputs.len();
        previous_result = call(inputs[index]);
        total = total.wrapping_add(previous_result);
    }
    total
}
