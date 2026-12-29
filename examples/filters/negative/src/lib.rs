//! Invert every channel in place.
use filters_api::{ImageFilter, ImageFilterModule};

struct Negative;

impl ImageFilter for Negative {
    fn create() -> Self {
        Self
    }

    fn apply(&self, rgb: &mut [u8]) {
        for channel in rgb {
            *channel = 255 - *channel;
        }
    }
}

traitport::export!(ImageFilterModule => Negative);
