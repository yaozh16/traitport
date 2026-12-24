//! Read 32 spec/executor pairs, validate IDs and build a fresh host name index. Inject duplicate names and mismatched IDs. Discovery I/O excluded.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

use api::OperationDyn;
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Load a trusted case-specific cdylib and check its factory signature.
    let factory = unsafe {
        api::load(
            &run.directory
                .join("libbusiness_operations_tool_registry_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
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
