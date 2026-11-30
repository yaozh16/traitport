//! Run the workload in the host and call the bound Wasm exports.
mod constants;
mod timing;
mod workload;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};
use workload::Objects;
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    let module = Module::from_file(
        &engine,
        directory.join("object_lifecycle_mixed_lifetime_replacement_wasmtime_plugin_a.wasm"),
    )
    .unwrap();
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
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
    let mut objects = Objects::new(run.replacement_count, &mut store, &create);
    let mut preparation = preparing.elapsed();
    black_box(objects.execute(
        run.count.min(constants::WARMUP_LIMIT),
        &mut store,
        &create,
        &call,
        &destroy,
    ));
    // Rebuild initial objects after warm-up, outside the operation timer.
    let restoring = Stamp::now();
    objects.destroy(&mut store, &destroy);
    let mut objects = Objects::new(run.replacement_count, &mut store, &create);
    let restored = restoring.elapsed();
    preparation.0 += restored.0;
    preparation.1 += restored.1;
    let stamp = Stamp::now();
    let checksum = black_box(objects.execute(run.count, &mut store, &create, &call, &destroy));
    let elapsed = stamp.elapsed();
    Run::output(loading, preparation, elapsed, checksum);
    objects.destroy(&mut store, &destroy);
}
