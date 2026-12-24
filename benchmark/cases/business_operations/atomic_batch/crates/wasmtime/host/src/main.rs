//! Copy the eight updates into Wasm memory for each atomic or prefix write.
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
            .join("business_operations_atomic_batch_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let create = instance
        .get_typed_func::<(), u32>(&mut store, "create")
        .unwrap();
    let input = instance
        .get_typed_func::<u32, u32>(&mut store, "input")
        .unwrap();
    let write = instance
        .get_typed_func::<(u32, u32), u64>(&mut store, "write")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let service = create.call(&mut store, ()).unwrap();
    let offset = input.call(&mut store, service).unwrap() as usize;
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut data = [1u64, 2, 3, 4, 5, 6, 7, 8];
            if i % 4 >= 2 {
                data[3] = 0;
            }
            for (bytes, item) in memory.data_mut(&mut store)[offset..offset + 64]
                .chunks_exact_mut(8)
                .zip(black_box(&data))
            {
                bytes.copy_from_slice(&item.to_le_bytes());
            }
            let result = write
                .call(&mut store, (service, u32::from(black_box(i % 2 == 1))))
                .unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    destroy.call(&mut store, service).unwrap();
}
