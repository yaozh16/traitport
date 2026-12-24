//! Fidius implementation of transaction finish.

use api::{__fidius_Operation, Operation};

#[derive(Default)]
struct Ledger {
    open: Option<(u64, u64)>,
    value: u64,
}

#[derive(Default)]
struct Service(std::sync::Mutex<Ledger>);

type Config = ();

impl Service {
    fn configure(_: Config) -> Self {
        Self::default()
    }
}

#[fidius::plugin_impl(Operation, config = Config)]
impl Operation for Service {
    fn begin(&self, id: u64) -> bool {
        let mut ledger = self.0.lock().unwrap();
        if ledger.open.is_some() {
            return false;
        }
        ledger.open = Some((id, ledger.value));
        true
    }
    fn stage(&self, x: u64) {
        let mut ledger = self.0.lock().unwrap();
        let (_, pending) = ledger.open.as_mut().unwrap();
        *pending = pending.rotate_left(7) ^ x;
    }
    fn finish(&self, id: u64, commit: bool) -> u64 {
        let mut ledger = self.0.lock().unwrap();
        let Some((owner, staged)) = ledger.open else {
            return u64::MAX;
        };
        if owner != id {
            return u64::MAX;
        }
        // A rejected token must leave the current transaction untouched.
        ledger.open = None;
        if commit {
            ledger.value = staged;
        }
        ledger.value
    }
}

fidius::fidius_plugin_registry!();
