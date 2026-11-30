//! Run the workload in the host and call the bound Wasm exports.
mod timing;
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
            .join("library_loading_open_and_bind_wasmtime_plugin_a.wasm"),
    )
    .unwrap();
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let _create = instance
        .get_typed_func::<u64, u32>(&mut store, "create")
        .unwrap();
    let _call = instance
        .get_typed_func::<(u32, u64), u64>(&mut store, "call")
        .unwrap();
    let _destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let elapsed = loading.elapsed();
    Run::output(elapsed, (0, 0), elapsed, 0);
}
