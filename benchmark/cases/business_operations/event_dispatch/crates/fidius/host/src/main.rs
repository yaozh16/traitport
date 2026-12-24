//! Look up event names in a prepared host registry. Reject unknown events or missing required fields before calling a handler.

mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let plugin = api::load(
        &run.directory
            .join("libbusiness_operations_event_dispatch_fidius_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();

    let service = api::create(plugin);
    let registry = std::collections::BTreeMap::from([("start", (1u64, 1u64)), ("end", (2, 3))]);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let name = black_box(["start", "end", "other", "end"][i as usize % 4]);
            let fields = black_box([1, 1, 3, 3][i as usize % 4]);
            let result = match registry.get(name) {
                None => 11,
                Some(&(id, required)) if fields & required == required => {
                    service.dispatch(&id, &fields).unwrap()
                }
                Some(_) => 12,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
