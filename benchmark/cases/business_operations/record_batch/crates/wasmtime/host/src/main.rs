//! Encode the selected record prefix with all nested paths on each Wasm call.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};

use std::io::Write;
struct Record {
    id: u64,
    paths: Vec<String>,
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("business_operations_record_batch_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let allocate = instance
        .get_typed_func::<u32, u32>(&mut store, "allocate")
        .unwrap();
    let inspect = instance
        .get_typed_func::<(u32, u32), u64>(&mut store, "inspect")
        .unwrap();
    let release = instance
        .get_typed_func::<(u32, u32), ()>(&mut store, "release")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let records: Vec<_> = (0..64)
        .map(|id| Record {
            id,
            paths: (0..1 + id % 4).map(|k| format!("path/{id}/{k}")).collect(),
        })
        .collect();
    let capacity: usize = records
        .iter()
        .map(|r| 12 + r.paths.iter().map(|s| 4 + s.len()).sum::<usize>())
        .sum();
    let input = allocate.call(&mut store, capacity as u32).unwrap();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let prefix = black_box(&records[..[1, 4, 16, 64][i as usize % 4]]);
            let mut output =
                &mut memory.data_mut(&mut store)[input as usize..input as usize + capacity];
            for record in prefix {
                output.write_all(&record.id.to_le_bytes()).unwrap();
                output
                    .write_all(&(record.paths.len() as u32).to_le_bytes())
                    .unwrap();
                for path in &record.paths {
                    output
                        .write_all(&(path.len() as u32).to_le_bytes())
                        .unwrap();
                    output.write_all(path.as_bytes()).unwrap();
                }
            }
            let length = capacity - output.len();
            let result = inspect.call(&mut store, (input, length as u32)).unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    release.call(&mut store, (input, capacity as u32)).unwrap();
}
