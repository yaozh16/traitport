use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn handle(&self, id: u64, fields: u64) -> u64 {
        id.rotate_left(7) ^ fields
    }
}
traitport::export!(api::OperationModule => Service);
