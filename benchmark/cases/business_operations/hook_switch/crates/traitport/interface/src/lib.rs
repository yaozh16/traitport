//! Shared value contract for the host and either plugin runtime.
#![no_std]

pub use traitport::data::{String, Vec};

#[traitport::interface(id = "org.traitport.business.hook_switch", version = 1)]
#[cfg_attr(
    feature = "traitport-lightweight",
    traitport::binding_strategy = "lightweight"
)]
pub trait Operation {
    fn before(&self, value: u64) -> Result<Option<u64>, u64>;
}
