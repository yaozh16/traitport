//! Run the workload in the host and call the bound Wasm exports.
#[path = "../../../../timing.rs"]
mod timing;
use timing::{Run, Stamp};
use wasmtime::{Engine, Linker, Module, Store};
fn main() {
    let (run, directory, plugin_path) = Run::from_args();
    let path = plugin_path.unwrap_or_else(|| {
        directory.join("plugin_chain_calls_one_plugin_recursive_instances_wasmtime_plugin_a.wasm")
    });
    let loading = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(&engine, path).unwrap();
    let mut store = Store::new(&engine, ());
    let mut linker = Linker::new(&engine);
    linker.allow_shadowing(true);
    // The leaf uses the same module but never invokes its child imports.
    linker.define_unknown_imports_as_traps(&module).unwrap();
    let mut root = linker.instantiate(&mut store, &module).unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    for _ in 1..run.depth.get() {
        linker.instance(&mut store, "child", root).unwrap();
        root = linker.instantiate(&mut store, &module).unwrap();
    }
    let create = root
        .get_typed_func::<(u32, u64), u32>(&mut store, "create")
        .unwrap();
    let call = root
        .get_typed_func::<(u32, u64, u64), u64>(&mut store, "call")
        .unwrap();
    let destroy = root
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let handle = create
        .call(&mut store, (run.depth.get(), run.seed))
        .unwrap();
    run.measure_calls(loading, preparing.elapsed(), |input| {
        call.call(&mut store, (handle, input[0], input[1])).unwrap()
    });
    destroy.call(&mut store, handle).unwrap();
}
