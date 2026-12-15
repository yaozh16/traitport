use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn complete(&self, id: u64) -> bool {
        id % 8 != 3
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
