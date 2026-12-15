use api::*;
#[derive(Default)]
struct Service {
    value: std::cell::Cell<u64>,
}
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn write(&self, values: &[u64], atomic: bool) -> u64 {
        let mut state = self.value.get();
        for &item in values {
            if item == 0 {
                return self.value.get();
            }
            state = state.rotate_left(3) ^ item;
            if !atomic {
                self.value.set(state);
            }
        }
        self.value.set(state);
        state
    }
}
traitport::export!(api::OperationModule => Service);
