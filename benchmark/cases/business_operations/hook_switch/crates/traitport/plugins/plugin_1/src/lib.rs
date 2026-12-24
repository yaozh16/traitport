//! Export the service using the policy declared on its interface.

use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn before(&self, value: u64) -> Result<Option<u64>, u64> {
        match value % 8 {
            0 => Err(value),
            1 => Ok(Some(value ^ 71)),
            _ => Ok(None),
        }
    }
}
traitport::export!(api::OperationModule => Service);
