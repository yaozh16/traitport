use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn stream(&self, seed: u64, visitor: &mut dyn FnMut(&[u8]) -> bool) -> u64 {
        for j in 0..4 {
            if !visitor(&(seed + j).to_le_bytes()) {
                return 0;
            }
        }
        if !visitor(&[]) {
            return 0;
        }
        for j in 0..8 {
            if !visitor(&(seed + j + 17).to_le_bytes()) {
                return 0;
            }
        }
        seed + 24
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
