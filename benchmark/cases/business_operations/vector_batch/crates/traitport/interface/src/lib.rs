pub use traitport::data::{String, Vec};

#[traitport::interface(id = "org.traitport.business.vector_batch", version = 1)]
pub trait Operation {
    fn embed(&self, texts: &[String], width: u64) -> Vec<Vec<f32>>;
}
