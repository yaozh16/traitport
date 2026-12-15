use api::*;
#[derive(Default)]
struct Service {
    index: std::cell::Cell<usize>,
}
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn active(&self) -> usize {
        self.index.set(self.index.get().wrapping_add(1));
        (self.index.get() >> 1) & 1
    }
    fn pending(&self) -> bool {
        self.index.get() & 1 != 0
    }
}
traitport::export!(api::OperationModule => Service);
