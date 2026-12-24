//! Ask the Wasm instance about pending work only when active is zero.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("business_operations_drain_gate_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let create = instance
        .get_typed_func::<(), u32>(&mut store, "create")
        .unwrap();
    let active = instance
        .get_typed_func::<u32, u32>(&mut store, "active")
        .unwrap();
    let pending = instance
        .get_typed_func::<u32, u32>(&mut store, "pending")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let service = create.call(&mut store, ()).unwrap();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for _ in 0..count {
            let result = u64::from(
                active.call(&mut store, service).unwrap() > 0
                    || pending.call(&mut store, service).unwrap() != 0,
            );
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    destroy.call(&mut store, service).unwrap();
}
