//! Pair each input text with one generated matrix row in guest memory.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};

use std::io::Write;

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("business_operations_vector_batch_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let allocate = instance
        .get_typed_func::<u32, u32>(&mut store, "allocate")
        .unwrap();
    let embed = instance
        .get_typed_func::<(u32, u32, u32), u64>(&mut store, "embed")
        .unwrap();
    let release_matrix = instance
        .get_typed_func::<(u32, u32), ()>(&mut store, "release_matrix")
        .unwrap();
    let release_input = instance
        .get_typed_func::<(u32, u32), ()>(&mut store, "release_input")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let texts: Vec<_> = (0..8).map(|j| format!("document-{j}")).collect();
    let capacity: usize = texts.iter().map(|s| 4 + s.len()).sum();
    let input = allocate.call(&mut store, capacity as u32).unwrap();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8][i as usize % 2];
            let width = black_box([32usize, 256][i as usize / 2 % 2]);
            let mut output =
                &mut memory.data_mut(&mut store)[input as usize..input as usize + capacity];
            for text in black_box(&texts[..n]) {
                output
                    .write_all(&(text.len() as u32).to_le_bytes())
                    .unwrap();
                output.write_all(text.as_bytes()).unwrap();
            }
            let len = capacity - output.len();
            let packed = embed
                .call(&mut store, (input, len as u32, width as u32))
                .unwrap();
            let ptr = packed as u32;
            let cells = (packed >> 32) as usize;
            // The guest returns the actual number of f32 values in a row-major allocation.
            let matrix = black_box(&memory.data(&store)[ptr as usize..ptr as usize + cells * 4]);
            let rows = matrix.chunks_exact(width * 4);
            assert!(rows.remainder().is_empty());
            assert_eq!(rows.len(), n);
            let mut result = i;
            for (text, row) in texts.iter().zip(rows) {
                result ^= text.len() as u64;
                for value in row.chunks_exact(4) {
                    result = result.rotate_left(5)
                        ^ u32::from_le_bytes(value.try_into().unwrap()) as u64;
                }
            }
            release_matrix
                .call(&mut store, (ptr, cells as u32))
                .unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    release_input
        .call(&mut store, (input, capacity as u32))
        .unwrap();
}
