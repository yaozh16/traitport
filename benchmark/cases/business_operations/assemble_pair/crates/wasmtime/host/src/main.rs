//! Load only selected Wasm modules, then apply each in selection order.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};

fn main() {
    let run = Run::from_args();
    assert_eq!(run.count, 1);
    let selection = std::env::args().nth(3).unwrap_or_else(|| "2,1".to_owned());
    let start = Stamp::now();
    let ids: Vec<u8> = selection
        .split(',')
        .map(|s| s.parse().expect("numeric plugin ID"))
        .collect();
    for (position, id) in ids.iter().enumerate() {
        assert!(
            (1..=2).contains(id) && !ids[..position].contains(id),
            "invalid or duplicate selection"
        );
    }
    let mut value = black_box(17u64);
    // Compilation, instantiation and export binding all belong to the first request.
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    let services: Vec<_> = ids
        .iter()
        .map(|id| {
            let module = Module::from_file(
                &engine,
                run.directory.join(format!(
                    "business_operations_assemble_pair_wasmtime_plugin_{id}.wasm"
                )),
            )
            .unwrap();
            let instance = Instance::new(&mut store, &module, &[]).unwrap();
            instance
                .get_typed_func::<u64, u64>(&mut store, "apply")
                .unwrap()
        })
        .collect();
    for apply in &services {
        value = apply.call(&mut store, value).unwrap();
    }
    let value = black_box(value);
    let elapsed = start.elapsed();
    Run::output(elapsed, (0, 0), elapsed, value);
}
