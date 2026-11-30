//! Static control with the same allocations, results and consumption.
mod consumer;
mod timing;
mod verification;
use timing::{Run, Stamp};
mod business;
mod constants;
mod report;
use report::Report;
struct Producer;
trait Produce {
    fn build(&self, request: u64) -> Report;
}
impl Produce for Producer {
    fn build(&self, request: u64) -> Report {
        business::build(request)
    }
}
fn main() {
    let (run, _directory) = Run::from_args();
    let loading = Stamp::now().elapsed();
    let preparing = Stamp::now();
    let object = std::hint::black_box(Producer);
    let method = std::hint::black_box(Producer::build as fn(&Producer, u64) -> Report);
    let build = |request| method(&object, request);
    verification::verify(&build);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        consumer::run(iterations, &build)
    });
}
