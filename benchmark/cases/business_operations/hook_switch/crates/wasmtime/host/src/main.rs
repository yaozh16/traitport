//! Apply a guest pre-hook before the host consumes the decision.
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
            .join("business_operations_hook_switch_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let allocate = instance
        .get_typed_func::<(), u32>(&mut store, "allocate")
        .unwrap();
    let before = instance
        .get_typed_func::<(u64, u32), u32>(&mut store, "before")
        .unwrap();
    let release = instance
        .get_typed_func::<u32, ()>(&mut store, "release")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let reply = allocate.call(&mut store, ()).unwrap();
    let offset = reply as usize;
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            // The tag is a scalar and a rewrite or denial carries a full u64.
            let tag = before.call(&mut store, (black_box(i), reply)).unwrap();
            let result = match tag {
                0 => i.rotate_left(3),
                1 => {
                    u64::from_le_bytes(memory.data(&store)[offset..offset + 8].try_into().unwrap())
                        .rotate_left(3)
                }
                2 => {
                    !u64::from_le_bytes(memory.data(&store)[offset..offset + 8].try_into().unwrap())
                }
                _ => unreachable!(),
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    release.call(&mut store, reply).unwrap();
}
