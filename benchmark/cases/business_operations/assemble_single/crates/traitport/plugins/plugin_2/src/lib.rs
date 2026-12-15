use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn apply(&self, x: u64) -> u64 {
        x.rotate_left(5) ^ 2
    }
}
traitport::export!(api::OperationModule => Service);
