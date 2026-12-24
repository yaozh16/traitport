//! Tool registration through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct Spec {
    name: String,
    id: u64,
    executor: u64,
}
struct ToolCatalog;
trait Catalog {
    fn describe(&self, id: u64, variant: u64) -> Spec;
}

impl Catalog for ToolCatalog {
    fn describe(&self, id: u64, variant: u64) -> Spec {
        Spec {
            name: format!("tool-{}", if variant == 0 && id == 31 { 0 } else { id }),
            id,
            executor: if variant == 1 && id == 31 { 0 } else { id },
        }
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = ToolCatalog;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Catalog>(&service);
    let preparation = start.elapsed();
    // Rebuild the index and reject duplicate names or mismatched IDs.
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
