//! Vector batch through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct Vectorizer;
impl Vectorizer {
    fn embed(&self, texts: &[String], width: u64) -> Vec<Vec<f32>> {
        texts
            .iter()
            .map(|s| {
                let seed = s
                    .as_bytes()
                    .iter()
                    .fold(0u32, |a, &b| a.wrapping_add(b as u32));
                (0..width).map(|j| (seed + j as u32) as f32).collect()
            })
            .collect()
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = Vectorizer;
    // Resolve each method once and keep the target opaque to the optimizer.
    let embed = black_box(Vectorizer::embed as fn(&Vectorizer, &[String], u64) -> Vec<Vec<f32>>);
    let texts: Vec<String> = (0..8).map(|j| format!("document-{j}")).collect();
    let preparation = start.elapsed();
    // Check the result count before pairing documents and vectors.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8][i as usize % 2];
            let width = [32, 256][(i as usize / 2) % 2];
            let rows = embed(&service, black_box(&texts[..n]), black_box(width));
            assert_eq!(rows.len(), n);
            let mut result = i;
            for (text, row) in texts.iter().zip(black_box(rows).iter()) {
                result ^= text.len() as u64;
                for x in row.iter() {
                    result = result.rotate_left(5) ^ x.to_bits() as u64;
                }
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
