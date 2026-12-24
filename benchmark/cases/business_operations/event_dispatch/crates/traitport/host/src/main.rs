mod timing;
use api::*;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let ids = [1];
    let images: std::vec::Vec<_> = ids
        .iter()
        .map(|id| unsafe {
            traitport::Library::open(run.directory.join(format!(
                "libbusiness_operations_event_dispatch_traitport_plugin_{}.so",
                id
            )))
            .unwrap()
        })
        .collect();
    let factories: std::vec::Vec<_> = images
        .iter()
        .map(|image| OperationModule::bind(image.module()).unwrap())
        .collect();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factories[0].create();
    // Keep all lookup bytes in one aligned block, independent of the linker's literal placement.
    #[repr(align(16))]
    struct EventNames([u8; 13]);
    static NAMES: EventNames = EventNames(*b"startendother");
    let names = std::str::from_utf8(&NAMES.0).unwrap();
    let (start_name, end_name, other) = (&names[..5], &names[5..8], &names[8..]);
    let registry =
        std::collections::BTreeMap::from([(start_name, (1u64, 1u64)), (end_name, (2, 3))]);
    let requests = [start_name, end_name, other, end_name];
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let name = black_box(requests[i as usize % 4]);
            let fields = black_box([1, 1, 3, 3][i as usize % 4]);
            let result = match registry.get(name) {
                None => 11,
                Some(&(id, required)) if fields & required == required => {
                    service.handle(id, fields)
                }
                Some(_) => 12,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
