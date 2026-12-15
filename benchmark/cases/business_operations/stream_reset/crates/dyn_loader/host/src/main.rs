mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let ids = [1];
    let factories: std::vec::Vec<_> = ids
        .iter()
        .map(|id| unsafe {
            api::load(&run.directory.join(format!(
                "libbusiness_operations_stream_reset_dyn_loader_plugin_{}.so",
                id
            )))
        })
        .collect();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factories[0]();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut visible = 0u64;
            let mut discarded = 0;
            let mut accept = |bytes: &[u8]| {
                if bytes.is_empty() {
                    discarded = visible;
                    visible = 0;
                } else {
                    visible =
                        visible.rotate_left(5) ^ u64::from_le_bytes(bytes.try_into().unwrap());
                }
                true
            };
            let last = service.stream(black_box(i), &mut accept);
            let result = last ^ visible ^ discarded.rotate_left(17);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
