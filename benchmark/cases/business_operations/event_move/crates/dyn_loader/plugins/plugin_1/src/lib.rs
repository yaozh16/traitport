use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn append(&self, event: Event) -> Result<u64, u64> {
        if event.id % 8 == 0 {
            Err(event.id)
        } else {
            Ok(event
                .bytes
                .iter()
                .fold(event.id, |a, &b| a.wrapping_add(b as u64)))
        }
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
