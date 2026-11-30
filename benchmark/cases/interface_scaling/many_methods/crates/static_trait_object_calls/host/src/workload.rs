//! Independent runtime input streams and result consumption for this implementation.
use std::hint::black_box;
pub struct Inputs {
    texts: Vec<String>,
}
impl Inputs {
    pub fn new() -> Self {
        let lengths = [0, 1, 7, 15, 16, 17, 31, 64, 129, 256];
        Self {
            texts: (0..256)
                .map(|i| {
                    std::iter::repeat_n(
                        char::from(b'a' + (i % 26) as u8),
                        lengths[i % lengths.len()],
                    )
                    .collect()
                })
                .collect(),
        }
    }
    pub fn run(
        &self,
        iterations: u64,
        population: usize,
        methods: usize,
        mut call: impl FnMut(usize, usize, u64, &str) -> u64,
    ) -> u64 {
        // Separate streams keep method, object, text and argument selection independent.
        let mut object = black_box(0x243f6a8885a308d3u64);
        let mut method = black_box(0x13198a2e03707344u64);
        let mut text = black_box(0xa4093822299f31d0u64);
        let mut value = black_box(0x082efa98ec4e6c89u64);
        let mut checksum = 0u64;
        for _ in 0..iterations {
            object = object
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            method ^= method << 13;
            method ^= method >> 7;
            method ^= method << 17;
            text = text
                .wrapping_mul(2862933555777941757)
                .wrapping_add(3037000493);
            value = value.wrapping_mul(3202034522624059733).wrapping_add(1);
            let result = call(
                (object >> 32) as usize % population,
                (method >> 32) as usize % methods,
                value,
                &self.texts[(text >> 32) as usize % 256],
            );
            checksum = checksum.rotate_left(9) ^ result;
        }
        black_box(checksum)
    }
}
