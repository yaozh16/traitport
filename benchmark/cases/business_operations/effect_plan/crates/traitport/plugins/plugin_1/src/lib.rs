use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn classify(&self, id: u64) -> u64 {
        match id % 16 {
            2 => 2,
            11 => 1,
            _ => 0,
        }
    }
}
traitport::export!(api::OperationModule => Service);
