//! Produce a newly owned report for each request.
#![cfg_attr(all(feature = "linux-plugin-runtime", not(feature = "std")), no_std)]

#[cfg(all(feature = "linux-plugin-runtime", not(feature = "std")))]
traitport::linux_plugin_runtime!();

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
