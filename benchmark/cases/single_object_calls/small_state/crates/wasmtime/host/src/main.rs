//! Measure host-to-Wasm calls with compilation and binding outside the timed loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("single_object_calls_small_state_wasmtime_plugin_a.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let create = instance
        .get_typed_func::<u64, u32>(&mut store, "create")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let call = instance
        .get_typed_func::<(u32, u64), u64>(&mut store, "call")
        .unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = create.call(&mut store, black_box(17)).unwrap();
    let preparation = preparing.elapsed();
    // Keep the dependent loop in the host: every iteration crosses the Wasm boundary.
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            previous_result = call
                .call(&mut store, (object, previous_result.rotate_left(7) ^ i))
                .unwrap();
        }
        black_box(previous_result)
    });
    destroy.call(&mut store, object).unwrap();
}
