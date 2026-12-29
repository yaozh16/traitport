//! Map shadows to indigo and highlights to mint.
use filters_api::{ImageFilter, ImageFilterModule};

struct Duotone;

impl ImageFilter for Duotone {
    fn create() -> Self {
        Self
    }

    fn apply(&self, rgb: &mut [u8]) {
        for pixel in rgb.as_chunks_mut::<3>().0 {
            // Integer approximation of the luma of an RGB pixel.
            let light =
                (54 * u32::from(pixel[0]) + 183 * u32::from(pixel[1]) + 19 * u32::from(pixel[2]))
                    / 256;
            for ((channel, dark), bright) in pixel.iter_mut().zip([27, 12, 71]).zip([116, 255, 216])
            {
                *channel = (dark + (bright - dark) * light / 255) as u8;
            }
        }
    }
}

traitport::export!(ImageFilterModule => Duotone);
