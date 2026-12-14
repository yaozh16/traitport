//! Construct a fresh result directly in this implementation's owned containers.
use crate::constants::{TAG_COUNTS, TAG_SEED_ROTATION, TAG_SEED_STEP, TEXT_LENGTHS, VALUE_COUNTS};
use api::Report;
fn text(buffer: &mut [u8], seed: u64, length: usize) -> &str {
    let bytes = &mut buffer[..length];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = b'a' + (seed.wrapping_add(i as u64) % 26) as u8;
    }
    std::str::from_utf8(bytes).unwrap()
}
pub fn build(request: u64) -> Report {
    // Three base-4 digits enumerate all 64 combinations.
    let row = request.wrapping_sub(17) as usize % 64;
    let title = row % 4;
    let tags = row / 4 % 4;
    let values = row / 16;
    let tag_start = title + tags + values;
    let mut buffer = [0; TEXT_LENGTHS[3]];
    // Build each owning field once; no intermediate report is converted.
    Report {
        id: request,
        title: abi_stable::std_types::RString::from(text(
            &mut buffer,
            request,
            TEXT_LENGTHS[title],
        )),
        tags: (0..TAG_COUNTS[tags])
            .map(|i| {
                // Each tag has its own seed, separate from the title's character inputs.
                let seed = request.rotate_left(TAG_SEED_ROTATION)
                    ^ (i as u64 + 1).wrapping_mul(TAG_SEED_STEP);
                let length = TEXT_LENGTHS[(tag_start + i) % 4];
                abi_stable::std_types::RString::from(text(&mut buffer, seed, length))
            })
            .collect(),
        values: (0..VALUE_COUNTS[values])
            .map(|i| {
                request
                    .wrapping_mul(7919)
                    .wrapping_add((i as u64).wrapping_mul(17))
                    .wrapping_add(31)
            })
            .collect(),
    }
}
