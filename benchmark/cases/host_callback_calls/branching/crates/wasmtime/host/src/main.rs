//! Run the workload in the host and call the bound Wasm exports.
#[path = "../../../../host.rs"]
mod callback;
#[path = "../../../../../single/crates/wasmtime/host/src/timing.rs"]
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Caller, Engine, Instance, Linker, Module, Store};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let mut store = Store::new(&engine, [0u32; 2]);
    let module = Module::from_file(
        &engine,
        run.directory
            .join("host_callback_calls_branching_wasmtime_callback_target.wasm"),
    )
    .unwrap();
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let target_create = instance
        .get_typed_func::<u64, u32>(&mut store, "create")
        .unwrap();
    let target_call = instance
        .get_typed_func::<(u32, u64), u64>(&mut store, "call")
        .unwrap();
    let target_destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let mut linker = Linker::new(&engine);
    linker
        .func_wrap(
            "host",
            "callback",
            move |mut caller: Caller<'_, [u32; 2]>, input: u64| {
                let targets = *caller.data();
                callback::route(input, |route, input| {
                    target_call
                        .call(&mut caller, (targets[route], input))
                        .unwrap()
                })
            },
        )
        .unwrap();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("host_callback_calls_branching_wasmtime_callback_caller.wasm"),
    )
    .unwrap();
    let instance = linker.instantiate(&mut store, &module).unwrap();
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
    let targets = [18, 23].map(|seed| target_create.call(&mut store, black_box(seed)).unwrap());
    *store.data_mut() = targets;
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
    for target in targets {
        target_destroy.call(&mut store, target).unwrap();
    }
}
