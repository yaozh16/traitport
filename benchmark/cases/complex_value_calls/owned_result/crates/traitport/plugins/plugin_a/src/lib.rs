//! Produce a newly owned report for each request.

mod business;
mod constants;
#[derive(Default)]
struct Producer;
impl api::Producer for Producer {
    fn build(&self, request: u64) -> api::Report {
        business::build(request)
    }
}
traitport::export!(api::ProducerModule => Producer);
