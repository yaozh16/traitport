//! Stabby implementation of transaction finish.
use api::Operation;

#[derive(Default)]
struct Service {
    open: Option<(u64, u64)>,
    value: u64,
}
impl Operation for Service {
    extern "C" fn begin(&mut self, id: u64) -> bool {
        if self.open.is_some() {
            return false;
        }
        self.open = Some((id, self.value));
        true
    }
    extern "C" fn stage(&mut self, x: u64) {
        let (_, staged) = self.open.as_mut().unwrap();
        *staged = staged.rotate_left(7) ^ x;
    }
    extern "C" fn finish(&mut self, id: u64, commit: bool) -> u64 {
        let Some((owner, staged)) = self.open else {
            return u64::MAX;
        };
        if owner != id {
            return u64::MAX;
        }
        // Only the owning token can close the current transaction.
        self.open = None;
        if commit {
            self.value = staged;
        }
        self.value
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
