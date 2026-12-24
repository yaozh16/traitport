//! Build each event in a fresh guest allocation and transfer ownership to append.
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
            .join("business_operations_event_move_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let allocate = instance
        .get_typed_func::<u32, u32>(&mut store, "allocate")
        .unwrap();
    let append = instance
        .get_typed_func::<(u64, u32, u32, u32), u32>(&mut store, "append")
        .unwrap();
    let release = instance
        .get_typed_func::<u32, ()>(&mut store, "release")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let reply = allocate.call(&mut store, 8).unwrap();
    let offset = reply as usize;
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let len = [8, 32, 128, 512][i as usize % 4];
            let input = allocate.call(&mut store, len).unwrap();
            let bytes =
                &mut memory.data_mut(&mut store)[input as usize..input as usize + len as usize];
            for (j, byte) in bytes.iter_mut().enumerate() {
                *byte = i.wrapping_add(j as u64) as u8;
            }
            // append consumes the allocation on both the success and rejection paths.
            let ok = append
                .call(&mut store, black_box((i, input, len, reply)))
                .unwrap();
            let value =
                u64::from_le_bytes(memory.data(&store)[offset..offset + 8].try_into().unwrap());
            let result = if ok != 0 { value } else { !value };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    release.call(&mut store, reply).unwrap();
}
