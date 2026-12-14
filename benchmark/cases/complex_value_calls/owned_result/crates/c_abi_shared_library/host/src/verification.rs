//! Check actual field contents and independent result lifetimes before timing.
use api::Report;

pub fn verify(mut build: impl FnMut(u64) -> Report) {
    let first = build(17);
    let second = build(43);
    check(&first, 17);
    check(&second, 43);
    drop(first);
    check(&second, 43);
    let third = build(79);
    check(&second, 43);
    drop(second);
    check(&third, 79);
}
fn check(report: &Report, request: u64) {
    let row = (request - 17) as usize % 64;
    let lengths = [8, 16, 32, 128];
    let tag_start = row % 4 + row / 4 % 4 + row / 16;
    assert_eq!(report.id(), request);
    let text = |len, seed: u64| {
        (0..len)
            .map(|i| b'a' + (seed.wrapping_add(i) % 26) as u8)
            .collect::<Vec<_>>()
    };
    assert_eq!(report.title().as_bytes(), text(lengths[row % 4], request));
    assert_eq!(report.tag_count(), [1, 2, 4, 8][row / 4 % 4]);
    for i in 0..report.tag_count() {
        let seed = request.rotate_left(17) ^ (i as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        assert_eq!(
            report.tag(i).as_bytes(),
            text(lengths[(tag_start + i) % 4], seed)
        );
    }
    assert_eq!(report.values().len(), [4, 16, 32, 128][row / 16]);
    for (i, &value) in report.values().iter().enumerate() {
        assert_eq!(
            value,
            request
                .wrapping_mul(7919)
                .wrapping_add((i as u64).wrapping_mul(17))
                .wrapping_add(31)
        );
    }
}
