//! Project normalized particle positions into four tiles of an indexed GIF.
use gif::{Encoder, EncodingError, Frame, Repeat};
use std::io::Write;

const TILE: usize = 188;
const WIDTH: usize = TILE * 2;
const BACKGROUND: [u8; 3] = [10, 17, 32];
const COLORS: [[u8; 3]; 4] = [
    [64, 224, 199],
    [255, 160, 56],
    [80, 180, 255],
    [198, 122, 255],
];

pub fn encoder<W: Write>(out: W) -> Result<Encoder<W>, EncodingError> {
    // Four ramps share one global palette, so the colors stay stable across frames.
    let mut palette = Vec::new();
    for color in COLORS {
        for level in 0..64 {
            let t = level as f32 / 63.;
            for c in 0..3 {
                let base = BACKGROUND[c] as f32;
                let ink = color[c] as f32;
                let value = base
                    + (ink - base) * (t * 1.6).min(1.)
                    + (255. - ink) * (t * 2. - 1.25).max(0.);
                palette.push(value as u8);
            }
        }
    }
    let mut encoder = Encoder::new(out, WIDTH as u16, WIDTH as u16, &palette)?;
    encoder.set_repeat(Repeat::Infinite)?;
    Ok(encoder)
}

pub struct Canvas {
    density: Vec<f32>,
}

impl Canvas {
    pub fn new() -> Self {
        Self {
            density: vec![0.; WIDTH * WIDTH],
        }
    }

    pub fn plot(&mut self, tile: usize, xy: [f32; 2]) {
        // Distribute each particle over its four nearest pixels for smooth motion.
        let scale = TILE as f32 / 2. - 7.;
        let [x, y] = xy.map(|v| TILE as f32 / 2. + v.clamp(-1., 1.) * scale);
        let col = tile % 2 * TILE + x as usize;
        let row = tile / 2 * TILE + y as usize;
        let index = row * WIDTH + col;
        let (dx, dy) = (x.fract(), y.fract());
        self.density[index] += (1. - dx) * (1. - dy);
        self.density[index + 1] += dx * (1. - dy);
        self.density[index + WIDTH] += (1. - dx) * dy;
        self.density[index + WIDTH + 1] += dx * dy;
    }

    pub fn frame(self) -> Frame<'static> {
        let pixels: Vec<u8> = self
            .density
            .into_iter()
            .enumerate()
            .map(|(i, d)| {
                let tile = i / (WIDTH * TILE) * 2 + i % WIDTH / TILE;
                (tile * 64) as u8 + (63. * d / (d + 1.3)) as u8
            })
            .collect();
        let mut frame = Frame::from_indexed_pixels(WIDTH as u16, WIDTH as u16, pixels, None);
        frame.delay = 8;
        frame
    }
}
