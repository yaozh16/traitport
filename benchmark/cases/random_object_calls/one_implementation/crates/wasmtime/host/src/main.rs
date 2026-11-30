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
            .join("random_object_calls_one_implementation_wasmtime_plugin_a.wasm"),
    )
    .unwrap();
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let create = instance
        .get_typed_func::<(u64, u32), u32>(&mut store, "create")
        .unwrap();
    let state_base = instance
        .get_typed_func::<u32, u32>(&mut store, "state_base")
        .unwrap();
    let call = instance
        .get_typed_func::<(u32, u64), u64>(&mut store, "call")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let collection = create.call(&mut store, (black_box(17), 65_536)).unwrap();
    let base = state_base.call(&mut store, collection).unwrap();
    let states: Vec<_> = (0..65_536)
        .map(|index| base + index * size_of::<u64>() as u32)
        .collect();
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let index = previous_result as usize & 65_535;
            let state = states[index];
            previous_result = call
                .call(&mut store, (state, previous_result.rotate_left(7) ^ i))
                .unwrap();
        }
        black_box(previous_result)
    });
    destroy.call(&mut store, collection).unwrap();
}
