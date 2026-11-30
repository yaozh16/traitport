//! Include each record's encoding and memory transfer in the measured Wasm call.
mod timing;
mod verification;
mod wire;
mod workload;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        directory.join("complex_value_calls_borrowed_multiple_arguments_wasmtime_plugin_a.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let create = instance
        .get_typed_func::<(), u32>(&mut store, "create")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let inspect = instance
        .get_typed_func::<(u32, u32, u32, u32, u32), u64>(&mut store, "inspect")
        .unwrap();
    let allocate = instance
        .get_typed_func::<(), u32>(&mut store, "allocate_input")
        .unwrap();
    let free = instance
        .get_typed_func::<u32, ()>(&mut store, "free_input")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = create.call(&mut store, ()).unwrap();
    let buffer = allocate.call(&mut store, ()).unwrap();
    let records = verification::inputs();
    let mut call = |index: usize| {
        // Encode into guest memory every call rather than caching serialized records.
        let bytes =
            &mut memory.data_mut(&mut store)[buffer as usize..buffer as usize + wire::CAPACITY];
        let record = black_box(&records[index]);
        let (header_length, payload_length) = wire::encode(&record.header, &record.payload, bytes);
        inspect
            .call(
                &mut store,
                (
                    object,
                    buffer,
                    header_length as u32,
                    buffer + header_length as u32,
                    payload_length as u32,
                ),
            )
            .unwrap()
    };
    verification::verify(&records, &mut call);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |count| {
        workload::run(count, &mut call)
    });
    free.call(&mut store, buffer).unwrap();
    destroy.call(&mut store, object).unwrap();
}
