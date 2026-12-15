use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn before(&self, value: u64) -> Result<Option<u64>, u64> {
        match value % 8 {
            0 => Err(value),
            1 => Ok(Some(value ^ 71)),
            _ => Ok(None),
        }
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
