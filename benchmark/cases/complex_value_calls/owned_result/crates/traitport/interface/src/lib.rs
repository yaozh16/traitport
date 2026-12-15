//! Stable owning result; ordinary binding transfers its allocations when compatible.
#![cfg_attr(not(feature = "std"), no_std)]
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
pub trait Producer {
    fn build(&self, request: u64) -> Report;
}
#[cfg(feature = "std")]
pub fn load(path: &std::path::Path) -> ProducerModule<'static> {
    let image = Box::leak(Box::new(unsafe { traitport::Library::open(path) }.unwrap()));
    ProducerModule::bind(image.module()).unwrap()
}
