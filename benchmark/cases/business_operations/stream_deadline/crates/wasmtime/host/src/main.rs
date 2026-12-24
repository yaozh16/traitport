//! Send each scripted transport event and its elapsed time to the guest.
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
            .join("business_operations_stream_deadline_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let next = instance
        .get_typed_func::<(u32, u64, u64), u64>(&mut store, "next")
        .unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();

    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = next
                .call(
                    &mut store,
                    (
                        u32::from(black_box(i % 2 == 0)),
                        black_box(i % 13),
                        black_box(i % 3),
                    ),
                )
                .unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
