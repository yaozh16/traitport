//! Begin, stage and finish a transaction through separate Wasm exports.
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
            .join("business_operations_transaction_finish_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let create = instance
        .get_typed_func::<(), u32>(&mut store, "create")
        .unwrap();
    let begin = instance
        .get_typed_func::<(u32, u64), u32>(&mut store, "begin")
        .unwrap();
    let stage = instance
        .get_typed_func::<(u32, u64), ()>(&mut store, "stage")
        .unwrap();
    let finish = instance
        .get_typed_func::<(u32, u64, u32), u64>(&mut store, "finish")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let service = create.call(&mut store, ()).unwrap();
    assert_eq!(begin.call(&mut store, (service, 1)).unwrap(), 1);
    assert_eq!(begin.call(&mut store, (service, 2)).unwrap(), 0);
    stage.call(&mut store, (service, 7)).unwrap();
    assert_eq!(finish.call(&mut store, (service, 2, 1)).unwrap(), u64::MAX);
    assert_eq!(finish.call(&mut store, (service, 1, 0)).unwrap(), 0);
    assert_eq!(finish.call(&mut store, (service, 1, 1)).unwrap(), u64::MAX);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            assert_ne!(begin.call(&mut store, (service, black_box(i))).unwrap(), 0);
            stage.call(&mut store, (service, black_box(i + 1))).unwrap();
            let result = finish
                .call(&mut store, (service, i, u32::from(i % 4 != 0)))
                .unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    destroy.call(&mut store, service).unwrap();
}
