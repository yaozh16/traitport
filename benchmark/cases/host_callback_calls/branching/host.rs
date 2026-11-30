//! Select the target object and transform its input and output in the host.

pub fn route(request: u64, mut target: impl FnMut(usize, u64) -> u64) -> u64 {
    let input = request >> 1;
    if request & 1 == 0 {
        let key = input.rotate_left(5).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let result = target(0, key ^ (key >> 23));
        result.rotate_left(9).wrapping_add(input)
    } else {
        let key = input.wrapping_add(0xd6e8_feb8_6659_fd93).rotate_right(13);
        let result = target(1, key ^ (input >> 17));
        result.wrapping_mul(0xa24b_aed4_963e_e407) ^ input
    }
}
