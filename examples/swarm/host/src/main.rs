//! Bind one call across 65,536 particles from four independent motion libraries.
use std::{
    env,
    error::Error,
    f32::consts::TAU,
    fs::File,
    io::{BufWriter, Write},
};
use swarm_api::{MotionMixedMethod, MotionModule};
use traitport::Library;

mod render;

const PARTICLES: usize = 65_536;
const FRAMES: usize = 50;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let output = args
        .next()
        .ok_or("usage: swarm-host OUTPUT.gif A.so B.so C.so D.so")?;

    // SAFETY: The four paths must designate trusted libraries and dependencies.
    let mut images = Vec::new();
    for _ in 0..4 {
        let path = args
            .next()
            .ok_or("supply four motion libraries in panel order")?;
        images.push(unsafe { Library::open(path)? });
    }
    let modules = images
        .iter()
        .map(|image| MotionModule::bind(image.module()))
        .collect::<Result<Vec<_>, _>>()?;

    // Interleave origins. The index chooses the implementation as well as its state.
    let particles = (0..PARTICLES).map(|i| {
        let j = i / 4;
        let u = (j % 512) as f32 / 512.;
        let v = (j / 512) as f32 / 32.;
        modules[i % 4].create(u, v)
    });
    let position = MotionMixedMethod::position(particles);

    let mut encoder = render::encoder(BufWriter::new(File::create(output)?))?;
    for frame in 0..FRAMES {
        let phase = TAU * frame as f32 / FRAMES as f32;
        let mut canvas = render::Canvas::new();
        for i in 0..PARTICLES {
            let mut xy = [0.; 2];
            position(i, phase, &mut xy);
            canvas.plot(i % 4, xy);
        }
        encoder.write_frame(&canvas.frame())?;
    }
    encoder.into_inner()?.flush()?;
    Ok(())
}
