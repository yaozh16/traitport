//! Visit guest rows synchronously and count the row that ends the scan.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Caller, Engine, Linker, Module, Store};

#[derive(Default)]
struct Visitor {
    memory: Option<wasmtime::Memory>,
    seen: u64,
    hash: u64,
    limit: u64,
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("business_operations_scan_all_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, Visitor::default());
    let mut linker = Linker::new(&engine);
    linker
        .func_wrap(
            "host",
            "visit",
            |mut caller: Caller<'_, Visitor>, ptr: u32, len: u32| -> u32 {
                if len == 0 {
                    let visitor = caller.data_mut();
                    visitor.hash += 1;
                    return u32::from(visitor.limit != 0);
                }
                let memory = caller.data().memory.unwrap();
                let data = memory.data(&caller);
                let bytes = &data[ptr as usize..ptr as usize + len as usize];
                let value = u64::from_le_bytes(bytes.try_into().unwrap());
                let visitor = caller.data_mut();
                visitor.hash = visitor.hash.rotate_left(7) ^ value;
                visitor.seen += 1;
                u32::from(visitor.seen < visitor.limit)
            },
        )
        .unwrap();
    let instance = linker.instantiate(&mut store, &module).unwrap();
    let scan = instance
        .get_typed_func::<u64, u32>(&mut store, "scan")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    store.data_mut().memory = Some(memory);
    // A zero limit rejects the ready marker before any row is emitted.
    assert_eq!(scan.call(&mut store, 1).unwrap(), 0);
    assert_eq!(store.data().hash, 1);
    store.data_mut().limit = 64;
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let visitor = store.data_mut();
            visitor.hash = 0;
            visitor.seen = 0;
            let count = scan.call(&mut store, black_box(i)).unwrap();
            let visitor = store.data();
            let result = visitor.hash ^ u64::from(count).rotate_left(23) ^ visitor.seen;
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
