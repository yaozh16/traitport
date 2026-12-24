//! Shared value contract for the host and either plugin runtime.
#![no_std]

pub use traitport::data::{String, Vec};

#[cfg_attr(feature = "traitport-lightweight", traitport::lightweight)]
#[traitport::interface(id = "org.traitport.business.hook_switch", version = 1)]
pub trait Operation {
    fn before(&self, value: u64) -> Result<Option<u64>, u64>;
}
