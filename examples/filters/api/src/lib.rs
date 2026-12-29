//! All stages borrow the same row-major RGB buffer for one call at a time.
#[traitport::interface(id = "example.rgb-filter", version = 1)]
pub trait ImageFilter {
    fn create() -> Self;
    fn apply(&self, rgb: &mut [u8]);
}
