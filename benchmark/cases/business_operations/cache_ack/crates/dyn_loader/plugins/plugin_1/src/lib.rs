use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn submit(&self, keys: &[String], id: u64) -> Option<Result<u64, u64>> {
        let digest = keys
            .iter()
            .fold(id, |h, s| h.rotate_left(7) ^ s.as_bytes()[0] as u64);
        match id % 8 {
            0 => None,
            1 => Some(Err(digest)),
            _ => Some(Ok(digest)),
        }
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
