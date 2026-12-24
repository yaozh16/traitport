//! Transfer one shared host batch and issue a Wasm call for each overlapping route.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("business_operations_route_batch_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let allocate = instance
        .get_typed_func::<(), u32>(&mut store, "allocate")
        .unwrap();
    let consume = instance
        .get_typed_func::<u32, u64>(&mut store, "consume")
        .unwrap();
    let release = instance
        .get_typed_func::<u32, ()>(&mut store, "release")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let data: Vec<_> = (0..256u64).map(|x| x * 7919).collect();
    let routes = [0, 8, 16, 24].map(|offset| (offset..offset + 32).collect::<Vec<u32>>());
    let buffer = allocate.call(&mut store, ()).unwrap();
    let offset = buffer as usize;
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut result = i;
            // The four calls borrow the same batch. Transfer the batch once per operation.
            let bytes = &mut memory.data_mut(&mut store)[offset..offset + 256 * 8];
            for (chunk, value) in bytes.chunks_exact_mut(8).zip(black_box(&data)) {
                chunk.copy_from_slice(&value.to_le_bytes());
            }
            for route in &routes {
                let bytes =
                    &mut memory.data_mut(&mut store)[offset + 256 * 8..offset + 256 * 8 + 32 * 4];
                for (chunk, index) in bytes.chunks_exact_mut(4).zip(black_box(route)) {
                    chunk.copy_from_slice(&index.to_le_bytes());
                }
                result = result.rotate_left(11) ^ consume.call(&mut store, buffer).unwrap();
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    release.call(&mut store, buffer).unwrap();
}
