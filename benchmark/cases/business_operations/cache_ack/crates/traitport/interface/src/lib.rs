//! Shared value contract for the host and either plugin runtime.
#![no_std]

pub use traitport::data::Utf8View;

#[traitport::interface(id = "org.traitport.business.cache_ack", version = 1)]
#[cfg_attr(
    feature = "traitport-lightweight",
    traitport::binding_strategy = "lightweight"
)]
pub trait Operation {
    fn submit(&self, keys: &[Utf8View<'_>], id: u64) -> Option<Result<u64, u64>>;
}
