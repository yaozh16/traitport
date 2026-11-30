//! Construct a fresh result directly in this implementation's owned containers.
use crate::constants::{
    TAG_COUNT, TAG_LEN, TAG_SEED_ROTATION, TAG_SEED_STEP, TITLE_LEN, VALUE_COUNT,
};
use api::Report;
fn text<const N: usize>(seed: u64) -> [u8; N] {
    std::array::from_fn(|i| b'a' + (seed.wrapping_add(i as u64) % 26) as u8)
}
pub fn build(request: u64) -> Report {
    let title = text::<TITLE_LEN>(request);
    // Build each owning field once; no intermediate report is converted.
    Report {
        id: request,
        title: abi_stable::std_types::RString::from(std::str::from_utf8(&title).unwrap()),
        tags: (0..TAG_COUNT)
            .map(|i| {
                // Each tag has its own seed, separate from the title's character inputs.
                let seed = request.rotate_left(TAG_SEED_ROTATION)
                    ^ (i as u64 + 1).wrapping_mul(TAG_SEED_STEP);
                let bytes = text::<TAG_LEN>(seed);
                abi_stable::std_types::RString::from(std::str::from_utf8(&bytes).unwrap())
            })
            .collect(),
        values: (0..VALUE_COUNT)
            .map(|i| {
                request
                    .wrapping_mul(7919)
                    .wrapping_add((i as u64).wrapping_mul(17))
                    .wrapping_add(31)
            })
            .collect(),
    }
}
