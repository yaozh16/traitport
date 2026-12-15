pub use traitport::data::{String, Vec};
#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Event {
    pub id: u64,
    pub bytes: Vec<u8>,
}
#[traitport::interface(id = "org.traitport.business.event_move", version = 1)]
pub trait Operation {
    fn append(&self, event: Event) -> Result<u64, u64>;
}
