//! Run the workload in the host and call the bound Wasm exports.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Linker, Module, Store};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    // Bind each parent directly to the child instance's exports in the same store.
    let mut linker = Linker::new(&engine);
    linker.allow_shadowing(true);
    let mut root = None;
    for file in [
        "plugin_chain_calls_four_plugins_scalar_input_wasmtime_plugin_a4.wasm",
        "plugin_chain_calls_four_plugins_scalar_input_wasmtime_plugin_a3.wasm",
        "plugin_chain_calls_four_plugins_scalar_input_wasmtime_plugin_a2.wasm",
        "plugin_chain_calls_four_plugins_scalar_input_wasmtime_plugin_a1.wasm",
    ] {
        let module = Module::from_file(&engine, run.directory.join(file)).unwrap();
        let instance = linker.instantiate(&mut store, &module).unwrap();
        linker.instance(&mut store, "child", instance).unwrap();
        root = Some(instance);
    }
    let instance = root.unwrap();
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
    let object = create.call(&mut store, black_box(17)).unwrap();
    let preparation = preparing.elapsed();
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
