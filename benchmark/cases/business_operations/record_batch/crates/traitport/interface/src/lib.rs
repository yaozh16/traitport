pub use traitport::data::{String, Vec};
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Record {
    pub id: u64,
    pub paths: Vec<String>,
}
#[traitport::interface(id = "org.traitport.business.record_batch", version = 1)]
pub trait Operation {
    fn inspect(&self, records: &[Record]) -> u64;
}
