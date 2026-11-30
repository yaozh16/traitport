//! Decode and release every guest report within its measured operation.
mod consumer;
mod report;
mod timing;
mod verification;
mod wire;
use report::Report;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        directory.join("complex_value_calls_owned_result_wasmtime_plugin_a.wasm"),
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
    let call = instance
        .get_typed_func::<(u32, u64), u64>(&mut store, "build")
        .unwrap();
    let release = instance
        .get_typed_func::<(u32, u32), ()>(&mut store, "release")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = create.call(&mut store, ()).unwrap();
    let mut build = |request| {
        let packed = call.call(&mut store, (object, request)).unwrap();
        let pointer = packed as u32;
        let length = (packed >> 32) as u32;
        let data = memory.data(&store);
        let report = wire::decode(&data[pointer as usize..pointer as usize + length as usize]);
        release.call(&mut store, (pointer, length)).unwrap();
        report
    };
    verification::verify(&mut build);
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        consumer::run(iterations, &mut build)
    });
    destroy.call(&mut store, object).unwrap();
}
