//! Run the workload in the host and call the bound Wasm exports.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    let module = Module::from_file(
        &engine,
        run.directory
            .join("object_lifecycle_create_call_drop_owned_fields_wasmtime_plugin_a.wasm"),
    )
    .unwrap();
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let create = instance
        .get_typed_func::<u64, u32>(&mut store, "create")
        .unwrap();
    let call = instance
        .get_typed_func::<(u32, u64), u64>(&mut store, "call")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let object = black_box(create.call(&mut store, previous_result & 255).unwrap());
            previous_result = call
                .call(&mut store, (object, previous_result.rotate_left(7) ^ i))
                .unwrap();
            destroy.call(&mut store, object).unwrap();
        }
        black_box(previous_result)
    });
}
