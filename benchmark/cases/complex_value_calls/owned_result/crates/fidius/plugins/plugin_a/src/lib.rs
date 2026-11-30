//! Generate a report before Fidius serializes and releases its reply.
mod business;
mod constants;
use api::{__fidius_PluginTraitA, PluginTraitA};
struct Producer;
impl Producer {
    fn configure(_: u64) -> Self {
        Self
    }
}
#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for Producer {
    fn build(&self, request: u64) -> api::Report {
        business::build(request)
    }
}
fidius::fidius_plugin_registry!();
