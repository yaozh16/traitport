//! Construct reports directly in Stabby owning containers.
mod business;
mod constants;
struct Producer;
impl api::PluginTraitA for Producer {
    extern "C" fn build(&self, request: u64) -> api::Report {
        business::build(request)
    }
}
#[stabby::export]
pub unsafe extern "C" fn create(_: u64) -> api::Object {
    stabby::boxed::Box::new(Producer).into()
}
