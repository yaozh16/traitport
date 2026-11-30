//! Inspect borrowed records through the static control's dispatch form.
mod timing;
mod verification;
mod workload;
use std::hint::black_box;
use timing::{Run, Stamp};
trait Inspect {
    fn inspect(&self, header: &workload::Header, payload: &workload::Payload) -> u64;
}
struct Inspector;
impl Inspect for Inspector {
    fn inspect(&self, header: &workload::Header, payload: &workload::Payload) -> u64 {
        workload::Digest::record(
            header.id,
            header.title.as_bytes(),
            payload.tags.iter().map(|tag| tag.as_bytes()),
            &payload.values,
        )
    }
}
fn main() {
    let (run, _directory) = Run::from_args();
    let loading = Stamp::now().elapsed();
    let preparing = Stamp::now();
    let object: Box<dyn Inspect> = black_box(Box::new(Inspector));
    let records = verification::inputs();
    verification::verify(&records, |index| {
        let input = black_box(&records[index]);
        object.inspect(&input.header, &input.payload)
    });
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |count| {
        workload::run(count, |index| {
            let input = black_box(&records[index]);
            object.inspect(&input.header, &input.payload)
        })
    });
}
