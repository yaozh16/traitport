//! Host buffers, deterministic selection and complete output consumption.
use std::hint::black_box;
mod verification;

pub const OFFSET: u64 = 17;
pub const BLOCKS: usize = 8;
pub const LENGTH: usize = 32;

#[repr(align(64))]
pub struct Inputs([[u64; LENGTH]; BLOCKS]);
impl Inputs {
    pub fn new() -> Self {
        Self(std::array::from_fn(|block| {
            std::array::from_fn(|index| ((block * LENGTH + index) as u64) * 7919 + 31)
        }))
    }
    pub fn reset(&mut self) {
        *self = Self::new();
    }
    pub fn run(&mut self, count: u64, apply: &mut impl FnMut(&mut [u64])) -> u64 {
        let mut checksum = 0u64;
        for iteration in 0..count {
            let values = black_box(&mut self.0[iteration as usize % BLOCKS]);
            apply(values);
            // Every implementation exposes the complete updated host buffer here.
            for &value in black_box(values.as_slice()) {
                checksum = checksum.rotate_left(7) ^ value;
            }
        }
        black_box(checksum)
    }
}
