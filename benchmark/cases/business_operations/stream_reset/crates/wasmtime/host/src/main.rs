//! Accumulate guest deltas in a host callback and keep the discarded prefix.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Caller, Engine, Linker, Module, Store};

#[derive(Default)]
struct Stream {
    memory: Option<wasmtime::Memory>,
    visible: u64,
    discarded: u64,
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("business_operations_stream_reset_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, Stream::default());
    let mut linker = Linker::new(&engine);
    linker
        .func_wrap(
            "host",
            "visit",
            |mut caller: Caller<'_, Stream>, ptr: u32, len: u32| -> u32 {
                if len == 0 {
                    let state = caller.data_mut();
                    state.discarded = state.visible;
                    state.visible = 0;
                } else {
                    let memory = caller.data().memory.unwrap();
                    let bytes = &memory.data(&caller)[ptr as usize..ptr as usize + len as usize];
                    let value = u64::from_le_bytes(bytes.try_into().unwrap());
                    let state = caller.data_mut();
                    state.visible = state.visible.rotate_left(5) ^ value;
                }
                1
            },
        )
        .unwrap();
    let instance = linker.instantiate(&mut store, &module).unwrap();
    let stream = instance
        .get_typed_func::<u64, u64>(&mut store, "stream")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    store.data_mut().memory = Some(memory);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let state = store.data_mut();
            state.visible = 0;
            state.discarded = 0;
            let last = stream.call(&mut store, black_box(i)).unwrap();
            let state = store.data();
            let result = last ^ state.visible ^ state.discarded.rotate_left(17);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
