use api::*;
#[derive(Default)]
struct Service {
    index: std::cell::Cell<usize>,
}
impl Operation for Service {
    fn active(&self) -> usize {
        self.index.set(self.index.get().wrapping_add(1));
        (self.index.get() >> 1) & 1
    }
    fn pending(&self) -> bool {
        self.index.get() & 1 != 0
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
