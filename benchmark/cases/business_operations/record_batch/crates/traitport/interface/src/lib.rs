//! Shared value contract for the host and either plugin runtime.
#![no_std]

pub use traitport::data::{String, Vec};
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Record {
    pub id: u64,
    pub paths: Vec<String>,
}
#[traitport::interface(id = "org.traitport.business.record_batch", version = 1)]
#[cfg_attr(
    feature = "traitport-lightweight",
    traitport::binding_strategy = "lightweight"
)]
pub trait Operation {
    fn inspect(&self, records: &[Record]) -> u64;
}
