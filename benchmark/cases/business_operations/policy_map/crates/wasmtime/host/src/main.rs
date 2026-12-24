//! Pack a sorted host policy into the reusable guest input on every call.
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
            .join("business_operations_policy_map_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let allocate = instance
        .get_typed_func::<u32, u32>(&mut store, "allocate")
        .unwrap();
    let evaluate = instance
        .get_typed_func::<(u32, u32), u64>(&mut store, "evaluate")
        .unwrap();
    let release = instance
        .get_typed_func::<(u32, u32), ()>(&mut store, "release")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let maps = [1, 4, 16, 64].map(|n| {
        (0..n)
            .map(|j| (format!("key-{j}"), "v".repeat(1 + j % 32)))
            .collect::<std::collections::BTreeMap<_, _>>()
    });
    let capacity: usize = maps[3].iter().map(|(k, v)| 8 + k.len() + v.len()).sum();
    let input = allocate.call(&mut store, capacity as u32).unwrap();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            // Encode each key and value anew, in map order, using little-endian lengths.
            let mut output =
                &mut memory.data_mut(&mut store)[input as usize..input as usize + capacity];
            for (key, value) in black_box(&maps[i as usize % 4]) {
                for field in [key, value] {
                    output
                        .write_all(&(field.len() as u32).to_le_bytes())
                        .unwrap();
                    output.write_all(field.as_bytes()).unwrap();
                }
            }
            let length = capacity - output.len();
            let result = evaluate
                .call(&mut store, (input, black_box(length as u32)))
                .unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    release.call(&mut store, (input, capacity as u32)).unwrap();
}
