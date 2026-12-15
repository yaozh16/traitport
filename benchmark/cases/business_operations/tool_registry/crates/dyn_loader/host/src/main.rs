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
                "libbusiness_operations_tool_registry_dyn_loader_plugin_{}.so",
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
            let mut names = std::collections::BTreeSet::new();
            let mut result = 0;
            for id in 0..32 {
                let spec = service.describe(black_box(id), i % 8);
                if spec.id != spec.executor {
                    result = 1;
                    break;
                }
                if !names.insert(spec.name.as_str().to_owned()) {
                    result = 2;
                    break;
                }
                result += 1;
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
