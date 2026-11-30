//! Inspect borrowed records through the static control's dispatch form.
mod timing;
mod verification;
mod workload;
use std::hint::black_box;
use timing::{Run, Stamp};
struct Inspector;
impl Inspector {
    fn inspect(&self, record: &workload::Record) -> u64 {
        record.digest()
    }
}
fn main() {
    let (run, _directory) = Run::from_args();
    let loading = Stamp::now().elapsed();
    let preparing = Stamp::now();
    let object = black_box(Inspector);
    let call = black_box(Inspector::inspect as fn(&Inspector, &workload::Record) -> u64);
    let records = verification::inputs();
    verification::verify(&records, |index| call(&object, black_box(&records[index])));
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |count| {
        workload::run(count, |index| call(&object, black_box(&records[index])))
    });
}
