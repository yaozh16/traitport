//! Pass the complete key prefix and decode an optional cache acknowledgement.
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
            .join("business_operations_cache_ack_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let allocate = instance
        .get_typed_func::<u32, u32>(&mut store, "allocate")
        .unwrap();
    let submit = instance
        .get_typed_func::<(u32, u32, u64), u32>(&mut store, "submit")
        .unwrap();
    let release = instance
        .get_typed_func::<(u32, u32), ()>(&mut store, "release")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let keys: Vec<_> = (0..64).map(|j| format!("{j:x}-hash-{j:016x}")).collect();
    let capacity: usize = keys.iter().map(|s| 4 + s.len()).sum();
    let input = allocate.call(&mut store, capacity as u32).unwrap();
    let offset = input as usize;
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let n = [1, 8, 64][i as usize % 3];
            let mut bytes = &mut memory.data_mut(&mut store)[offset..offset + capacity];
            for key in black_box(&keys[..n]) {
                bytes.write_all(&(key.len() as u32).to_le_bytes()).unwrap();
                bytes.write_all(key.as_bytes()).unwrap();
            }
            let used = capacity - bytes.len();
            // The guest replaces the consumed prefix with the acknowledgement payload.
            let tag = submit.call(&mut store, (input, used as u32, i)).unwrap();
            let result = match tag {
                0 => 0,
                1 => {
                    !u64::from_le_bytes(memory.data(&store)[offset..offset + 8].try_into().unwrap())
                }
                2 => {
                    u64::from_le_bytes(memory.data(&store)[offset..offset + 8].try_into().unwrap())
                        ^ n as u64
                }
                _ => unreachable!(),
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    release.call(&mut store, (input, capacity as u32)).unwrap();
}
