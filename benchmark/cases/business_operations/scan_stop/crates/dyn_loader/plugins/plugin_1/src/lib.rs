use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn scan(&self, seed: u64, visitor: &mut dyn FnMut(&[u8]) -> bool) -> usize {
        if !visitor(&[]) {
            return 0;
        }
        for j in 0..64 {
            let row = seed.wrapping_add(j).to_le_bytes();
            if !visitor(&row) {
                return j as usize + 1;
            }
        }
        64
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
