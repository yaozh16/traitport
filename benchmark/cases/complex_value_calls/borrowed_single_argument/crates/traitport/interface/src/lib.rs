//! Stable owning data; ordinary binding selects direct borrowing when compatible.
#![cfg_attr(not(feature = "std"), no_std)]
use traitport::data::{String, Vec};
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Header {
    pub id: u64,
    pub title: String,
}
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Payload {
    pub tags: Vec<String>,
    pub values: Vec<u64>,
}
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Record {
    pub header: Header,
    pub payload: Payload,
}

#[traitport::interface(
    id = "org.traitport.benchmark.complex_value_calls.borrowed_single_argument",
    version = 1
)]
pub trait Inspector {
    fn inspect(&self, record: &Record) -> u64;
}
#[cfg(feature = "std")]
pub fn load(path: &std::path::Path) -> InspectorModule<'static> {
    let image = Box::leak(Box::new(unsafe { traitport::Library::open(path) }.unwrap()));
    InspectorModule::bind(image.module()).unwrap()
}
