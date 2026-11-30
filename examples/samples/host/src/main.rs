use traitport::Library;
use samples_api::CalibrationModule;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .expect("usage: samples-host <plugin.so>");
    // The path must point to a trusted TraitPort plugin.
    let library = unsafe { Library::open(path)? };
    let module = CalibrationModule::bind(library.module())?;
    let calibration = module.create(2);

    let mut readings = [10, 20, 30];
    println!("Before: {readings:?}");
    calibration.apply(&mut readings);
    println!("After: {readings:?}");
    Ok(())
}
