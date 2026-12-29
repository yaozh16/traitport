//! Apply the same two filters in opposite orders to copies of a single input.
use filters_api::ImageFilterModule;
use std::{env, error::Error, path::PathBuf};
use traitport::Library;

mod preview;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let input = args
        .next()
        .ok_or("usage: filters-host IMAGE OUTPUT_DIR A.so B.so")?;
    let output = PathBuf::from(args.next().ok_or("missing output directory")?);
    let first = args.next().ok_or("missing first plugin")?;
    let second = args.next().ok_or("missing second plugin")?;

    // SAFETY: Both paths must refer to trusted filters and native dependencies.
    let library_a = unsafe { Library::open(first)? };
    let library_b = unsafe { Library::open(second)? };
    let a = ImageFilterModule::bind(library_a.module())?.create();
    let b = ImageFilterModule::bind(library_b.module())?.create();

    // Each run starts from the original. The two stages share its working buffer.
    let original = image::open(input)?.into_rgb8();
    let mut forward = original.clone();
    a.apply(forward.as_mut());
    b.apply(forward.as_mut());

    let mut reverse = original.clone();
    b.apply(reverse.as_mut());
    a.apply(reverse.as_mut());

    preview::save(&output, original, forward, reverse)?;
    Ok(())
}
