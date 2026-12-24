//! Fidius implementation of atomic batch.

use api::{__fidius_Operation, Operation};

#[derive(Default)]
struct Service(std::sync::Mutex<u64>);

type Config = ();

impl Service {
    fn configure(_: Config) -> Self {
        Self::default()
    }
}

#[fidius::plugin_impl(Operation, config = Config)]
impl Operation for Service {
    fn write(&self, values: [u64; 8], atomic: bool) -> u64 {
        // The wire carries exactly one batch. Only prefix mode exposes early writes.
        let mut state = self.0.lock().unwrap();
        let mut draft = *state;
        for value in values {
            if value == 0 {
                return *state;
            }
            draft = draft.rotate_left(3) ^ value;
            if !atomic {
                *state = draft;
            }
        }
        *state = draft;
        draft
    }
}

fidius::fidius_plugin_registry!();
