use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn describe(&self, id: u64, variant: u64) -> Spec {
        Spec {
            name: format!("tool-{}", if variant == 0 && id == 31 { 0 } else { id }).into(),
            id,
            executor: if variant == 1 && id == 31 { 0 } else { id },
        }
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
