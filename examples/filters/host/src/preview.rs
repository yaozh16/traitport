//! Save both full results and compare corresponding regions of the three images.
use image::{ImageResult, RgbImage};
use std::{fs, path::Path};

pub fn save(
    dir: &Path,
    mut original: RgbImage,
    forward: RgbImage,
    reverse: RgbImage,
) -> ImageResult<()> {
    fs::create_dir_all(dir)?;
    forward.save(dir.join("forward.jpg"))?;
    reverse.save(dir.join("reverse.jpg"))?;

    // Keep the left third of the original and reuse its storage for the preview.
    let width = original.width();
    for (x, y, pixel) in original.enumerate_pixels_mut() {
        if x >= width * 2 / 3 {
            *pixel = *reverse.get_pixel(x, y);
        } else if x >= width / 3 {
            *pixel = *forward.get_pixel(x, y);
        }
    }
    original.save(dir.join("comparison.jpg"))
}
