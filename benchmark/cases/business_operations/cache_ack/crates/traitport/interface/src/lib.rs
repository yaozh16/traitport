//! Shared value contract for the host and either plugin runtime.
#![no_std]

pub use traitport::data::Utf8View;

#[cfg_attr(feature = "traitport-lightweight", traitport::lightweight)]
#[traitport::interface(id = "org.traitport.business.cache_ack", version = 1)]
pub trait Operation {
    fn submit(&self, keys: &[Utf8View<'_>], id: u64) -> Option<Result<u64, u64>>;
}
