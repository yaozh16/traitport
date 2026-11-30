//! Define the dependent callback sequence for every caller implementation.

pub fn call_callbacks(seed: u64, input: u64, mut callback: impl FnMut(u64) -> u64) -> u64 {
    let local = input.wrapping_add(seed);
    if input & 1 == 0 {
        // Route to target 0, then use its result as the input for target 1.
        let first = callback(local & !1);
        callback(first.rotate_left(3) | 1).wrapping_add(seed)
    } else {
        // Start with target 1 and alternate routes, feeding back each result.
        let first = callback(local.rotate_left(7) | 1);
        let second = callback(first.wrapping_add(seed) & !1);
        let third = callback(second.rotate_right(11) | 1);
        callback(third.wrapping_sub(local) & !1) ^ seed
    }
}
