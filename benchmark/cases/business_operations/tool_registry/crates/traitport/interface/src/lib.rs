//! Shared value contract for the host and either plugin runtime.
#![no_std]

pub use traitport::data::{String, Vec};
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Spec {
    pub name: String,
    pub id: u64,
    pub executor: u64,
}
#[traitport::interface(id = "org.traitport.business.tool_registry", version = 1)]
#[cfg_attr(
    feature = "traitport-lightweight",
    traitport::binding_strategy = "lightweight"
)]
pub trait Operation {
    fn describe(&self, id: u64, variant: u64) -> Spec;
}
