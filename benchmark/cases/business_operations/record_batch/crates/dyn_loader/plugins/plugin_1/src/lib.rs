use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn inspect(&self, records: &[Record]) -> u64 {
        records.iter().fold(0u64, |h, r| {
            r.paths
                .iter()
                .flat_map(|s| s.as_bytes())
                .fold(h ^ r.id, |h, &b| h.rotate_left(3) ^ b as u64)
        })
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
