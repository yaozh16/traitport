//! Caller registration and target calculation contracts shared by both callback cases.
#[traitport::interface(id = "org.traitport.benchmark.host_callback_calls.caller", version = 1)]
pub trait Caller<'event> {
    fn create(seed: u64, callback: traitport::U64Callback<'event>) -> Self;
    fn call(&self, input: u64) -> u64;
}

#[traitport::interface(id = "org.traitport.benchmark.host_callback_calls.target", version = 1)]
pub trait Target {
    fn create(seed: u64) -> Self;
    fn call(&self, input: u64) -> u64;
}
