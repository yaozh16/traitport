//! Run the workload in the host and call the bound Wasm exports.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Caller, Engine, Instance, Linker, Module, Store};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    let module = Module::from_file(
        &engine,
        run.directory
            .join("host_callback_calls_single_wasmtime_callback_target.wasm"),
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
            move |mut caller: Caller<'_, ()>, object: u32, input: u64| -> wasmtime::Result<u64> {
                Ok(target_call
                    .call(&mut caller, (object, input.rotate_left(5)))?
                    .wrapping_add(19))
            },
        )
        .unwrap();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("host_callback_calls_single_wasmtime_callback_caller.wasm"),
    )
    .unwrap();
    let instance = linker.instantiate(&mut store, &module).unwrap();
    let create = instance
        .get_typed_func::<(u64, u32), u32>(&mut store, "create")
        .unwrap();
    let call = instance
        .get_typed_func::<(u32, u64), u64>(&mut store, "call")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let target_object = target_create.call(&mut store, black_box(18)).unwrap();
    let object = create
        .call(&mut store, (black_box(17), target_object))
        .unwrap();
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
    target_destroy.call(&mut store, target_object).unwrap();
}
