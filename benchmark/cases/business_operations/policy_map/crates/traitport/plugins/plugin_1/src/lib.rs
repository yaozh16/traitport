use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn evaluate(&self, fields: &[u8]) -> u64 {
        fields
            .iter()
            .fold(0u64, |h, &x| h.rotate_left(5) ^ u64::from(x))
    }
}
traitport::export!(api::OperationModule => Service);
