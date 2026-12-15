use api::*;
#[derive(Default)]
struct Service {
    open: std::cell::Cell<Option<(u64, u64)>>,
    value: std::cell::Cell<u64>,
}
impl Operation for Service {
    fn begin(&self, id: u64) -> bool {
        if self.open.get().is_some() {
            return false;
        }
        self.open.set(Some((id, self.value.get())));
        true
    }
    fn stage(&self, x: u64) {
        let (id, current) = self.open.get().unwrap();
        self.open.set(Some((id, current.rotate_left(7) ^ x)));
    }
    fn finish(&self, id: u64, commit: bool) -> u64 {
        let Some((owner, staged)) = self.open.get() else {
            return u64::MAX;
        };
        if owner != id {
            return u64::MAX;
        }
        self.open.set(None);
        if commit {
            self.value.set(staged);
        }
        self.value.get()
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
