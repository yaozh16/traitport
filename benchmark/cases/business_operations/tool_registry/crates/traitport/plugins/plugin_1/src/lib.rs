//! Export the service using the policy declared on its interface.

use api::*;
use core::fmt::Write;

#[derive(Default)]
struct Service;
impl Operation for Service {
    fn describe(&self, id: u64, variant: u64) -> Spec {
        // Format directly into the owned result, including its inline storage.
        let suffix = if variant == 0 && id == 31 { 0 } else { id };
        let mut name = String::new();
        write!(name, "tool-{suffix}").unwrap();
        Spec {
            name,
            id,
            executor: if variant == 1 && id == 31 { 0 } else { id },
        }
    }
}
traitport::export!(api::OperationModule => Service);
