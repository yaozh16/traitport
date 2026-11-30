//! Plugin state and method implementation.
#[path = "../../../../../caller.rs"]
mod caller;
struct CallbackCaller<'event> {
    seed: u64,
    callback: traitport::U64Callback<'event>,
}
impl CallbackCaller<'_> {
    fn calculate(&self, input: u64) -> u64 {
        caller::call_callbacks(self.seed, input, |input| self.callback.call(input))
    }
}
impl<'event> api::Caller<'event> for CallbackCaller<'event> {
    fn create(seed: u64, callback: traitport::U64Callback<'event>) -> Self {
        Self { seed, callback }
    }
    fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
// The provider preserves the callback lifetime in each registered plugin object.
struct Callers;
impl api::CallerProvider for Callers {
    type Object<'event> = CallbackCaller<'event>;
}
traitport::export!(api::CallerModule => Callers);
