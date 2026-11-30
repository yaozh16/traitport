//! Fixed report dimensions for this producer.
pub const TITLE_LEN: usize = 32;
pub const TAG_COUNT: usize = 4;
pub const TAG_LEN: usize = 8;
pub const VALUE_COUNT: usize = 32;

// Derive a separate character sequence for each tag.
pub const TAG_SEED_ROTATION: u32 = 17;
pub const TAG_SEED_STEP: u64 = 0x9e37_79b9_7f4a_7c15;
