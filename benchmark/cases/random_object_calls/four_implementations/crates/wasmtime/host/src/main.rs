//! Run the workload in the host and call the bound Wasm exports.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store, TypedFunc};
struct Plugin {
    create: TypedFunc<u64, u32>,
    call: TypedFunc<(u32, u64), u64>,
    destroy: TypedFunc<u32, ()>,
}

fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    let plugins = [
        "random_object_calls_four_implementations_wasmtime_plugin_a1.wasm",
        "random_object_calls_four_implementations_wasmtime_plugin_a2.wasm",
        "random_object_calls_four_implementations_wasmtime_plugin_a3.wasm",
        "random_object_calls_four_implementations_wasmtime_plugin_a4.wasm",
    ]
    .map(|file| {
        let module = Module::from_file(&engine, run.directory.join(file)).unwrap();
        let instance = Instance::new(&mut store, &module, &[]).unwrap();
        Plugin {
            create: instance.get_typed_func(&mut store, "create").unwrap(),
            call: instance.get_typed_func(&mut store, "call").unwrap(),
            destroy: instance.get_typed_func(&mut store, "destroy").unwrap(),
        }
    });
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let objects: Vec<_> = (0..65_536)
        .map(|i| {
            let plugin = &plugins[i as usize % plugins.len()];
            let handle = plugin.create.call(&mut store, black_box(17 + i)).unwrap();
            (plugin, handle)
        })
        .collect();
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let index = previous_result as usize & 65_535;
            let (plugin, handle) = objects[index];
            previous_result = plugin
                .call
                .call(&mut store, (handle, previous_result.rotate_left(7) ^ i))
                .unwrap();
        }
        black_box(previous_result)
    });
    for (plugin, handle) in objects {
        plugin.destroy.call(&mut store, handle).unwrap();
    }
}
