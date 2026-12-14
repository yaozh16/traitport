//! Report dimensions for one 64-request cycle.
pub const TEXT_LENGTHS: [usize; 4] = [8, 16, 32, 128];
pub const TAG_COUNTS: [usize; 4] = [1, 2, 4, 8];
pub const VALUE_COUNTS: [usize; 4] = [4, 16, 32, 128];

// Derive a separate character sequence for each tag.
pub const TAG_SEED_ROTATION: u32 = 17;
pub const TAG_SEED_STEP: u64 = 0x9e37_79b9_7f4a_7c15;
