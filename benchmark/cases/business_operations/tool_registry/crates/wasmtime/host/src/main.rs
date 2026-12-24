//! Index names from guest specifications after verifying their executor IDs.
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
            .join("business_operations_tool_registry_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let describe = instance
        .get_typed_func::<(u64, u64), u64>(&mut store, "describe")
        .unwrap();
    let release = instance
        .get_typed_func::<(u32, u32), ()>(&mut store, "release")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();

    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut names = std::collections::BTreeSet::new();
            let mut result = 0;
            for id in 0..32 {
                let packed = describe.call(&mut store, (black_box(id), i % 8)).unwrap();
                let ptr = packed as u32;
                let len = (packed >> 32) as u32;
                let spec = &memory.data(&store)[ptr as usize..ptr as usize + len as usize];
                let expected = u64::from_le_bytes(spec[..8].try_into().unwrap());
                let executor = u64::from_le_bytes(spec[8..16].try_into().unwrap());
                // Insert an owned name into the host index before dropping the guest record.
                let status = if expected != executor {
                    1
                } else if !names.insert(std::str::from_utf8(&spec[16..]).unwrap().to_owned()) {
                    2
                } else {
                    0
                };
                release.call(&mut store, (ptr, len)).unwrap();
                if status != 0 {
                    result = status;
                    break;
                }
                result += 1;
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
