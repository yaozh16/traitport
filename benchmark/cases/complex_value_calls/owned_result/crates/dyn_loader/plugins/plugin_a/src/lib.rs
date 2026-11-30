//! Produce reports through dyn-loader's native Rust trait.
mod business;
mod constants;
struct Producer;
impl api::PluginTraitA for Producer {
    fn build(&self, request: u64) -> api::Report {
        business::build(request)
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|_| api::Object::new(Producer)))
}
