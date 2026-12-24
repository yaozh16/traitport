//! Stable owning result; ordinary binding transfers its allocations when compatible.
#![no_std]
use traitport::data::{String, Vec};
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Report {
    pub id: u64,
    pub title: String,
    pub tags: Vec<String>,
    pub values: Vec<u64>,
}

#[traitport::interface(
    id = "org.traitport.benchmark.complex_value_calls.owned_result",
    version = 1
)]
#[cfg_attr(
    feature = "traitport-lightweight",
    traitport::binding_strategy = "lightweight"
)]
pub trait Producer {
    fn build(&self, request: u64) -> Report;
}
