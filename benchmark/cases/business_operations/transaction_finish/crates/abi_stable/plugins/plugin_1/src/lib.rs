//! Keep one staged transaction and consume its token only on a matching finish.
use abi_stable::prefix_type::PrefixTypeTrait;

#[derive(Default)]
struct Service {
    open: std::cell::Cell<Option<(u64, u64)>>,
    value: std::cell::Cell<u64>,
}

impl api::Operation for Service {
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

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service::default(), abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
