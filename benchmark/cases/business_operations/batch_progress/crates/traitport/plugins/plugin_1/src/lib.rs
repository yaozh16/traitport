use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn complete(&self, id: u64) -> bool {
        id % 8 != 3
    }
}
traitport::export!(api::OperationModule => Service);
