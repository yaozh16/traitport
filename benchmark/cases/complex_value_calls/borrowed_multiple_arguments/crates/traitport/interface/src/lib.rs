//! Stable owning data; ordinary binding selects direct borrowing when compatible.
#![no_std]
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

#[cfg_attr(feature = "traitport-lightweight", traitport::lightweight)]
#[traitport::interface(
    id = "org.traitport.benchmark.complex_value_calls.borrowed_multiple_arguments",
    version = 1
)]
pub trait Inspector {
    fn inspect(&self, header: &Header, payload: &Payload) -> u64;
}
