//! Shared interface for the independent dispatch consumer.
#[traitport::interface(id = "test.forward", version = 1)]
pub trait Step {
    fn create() -> Self;
    fn apply(&self, input: u64) -> u64;
}

#[traitport::interface(id = "test.relay", version = 1)]
pub trait Relay<'event> {
    fn register(callback: traitport::U64Callback<'event>) -> Self;
    fn submit(&self, request: u64) -> u64;
}

pub use traitport::{Library, U64Callbacks};
