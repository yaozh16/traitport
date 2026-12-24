//! Shared value contract for the host and either plugin runtime.
#![no_std]

pub use traitport::data::{String, Vec};
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Event {
    pub id: u64,
    pub bytes: Vec<u8>,
}
#[cfg_attr(feature = "traitport-lightweight", traitport::lightweight)]
#[traitport::interface(id = "org.traitport.business.event_move", version = 1)]
pub trait Operation {
    fn append(&self, event: Event) -> Result<u64, u64>;
}
