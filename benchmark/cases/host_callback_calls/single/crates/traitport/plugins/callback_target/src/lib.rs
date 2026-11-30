//! Plugin state and method implementation.
struct CallbackTarget {
    seed: u64,
}
impl CallbackTarget {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}
impl api::Target for CallbackTarget {
    fn create(seed: u64) -> Self {
        Self::new(seed)
    }
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
traitport::export!(heap; api::TargetModule => CallbackTarget);
