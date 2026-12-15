use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn apply(&self, x: u64) -> u64 {
        x.rotate_left(5) ^ 2
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
