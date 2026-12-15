pub use traitport::data::{String, Vec};

#[traitport::interface(id = "org.traitport.business.cache_ack", version = 1)]
pub trait Operation {
    fn submit(&self, keys: &[String], id: u64) -> Option<Result<u64, u64>>;
}
