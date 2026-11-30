//! Check the four-stage chain against known outputs for packed inputs.
#[path = "../src/plugins.rs"]
mod plugins;

fn pack_input(
    units: u64,
    extents: [u64; 3],
    index: u64,
    scale_flag: bool,
    magnitude: u64,
    adjust_flag: bool,
) -> u64 {
    (units - 1)
        | ((extents[0] - 1) << 10)
        | ((extents[1] - 1) << 16)
        | ((extents[2] - 1) << 22)
        | (index << 28)
        | (u64::from(scale_flag) << 31)
        | ((magnitude / 10) << 32)
        | (u64::from(adjust_flag) << 48)
}

#[test]
fn packed_inputs_produce_expected_results() {
    let root = plugins::create(17);
    for (input, expected) in [
        (pack_input(1, [1, 1, 1], 0, false, 0, false), 225),
        (pack_input(10, [30, 40, 60], 5, false, 6_800, true), 1_466),
        (pack_input(10, [31, 40, 60], 6, true, 6_810, true), 2_686),
        (pack_input(1_024, [1, 1, 1], 7, true, 106_800, true), 21_105),
        (pack_input(1, [64, 64, 64], 6, false, 106_810, true), 7_589),
        (
            pack_input(199, [13, 17, 29], 3, true, 390_000, false),
            1_519,
        ),
        (pack_input(199, [13, 17, 29], 3, true, 390_000, true), 4_031),
    ] {
        assert_eq!(root.call(input), expected);
    }
}
