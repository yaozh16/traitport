mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
pub struct Spec {
    pub name: String,
    pub id: u64,
    pub executor: u64,
}
#[derive(Default)]
struct Service1;
impl Service1 {
    fn describe(&self, id: u64, variant: u64) -> Spec {
        Spec {
            name: format!("tool-{}", if variant == 0 && id == 31 { 0 } else { id }).into(),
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
    let service = Service1::default();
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
