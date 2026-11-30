//! Measure host-to-Wasm calls with compilation and binding outside the timed loop.
mod inputs;
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};
fn main() {
    let (run, directory) = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        directory.join("slice_arguments_in_place_update_wasmtime_plugin_a.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let create = instance
        .get_typed_func::<u64, u32>(&mut store, "create")
        .unwrap();
    let destroy = instance
        .get_typed_func::<u32, ()>(&mut store, "destroy")
        .unwrap();
    let apply = instance
        .get_typed_func::<(u32, u32, u32), ()>(&mut store, "apply")
        .unwrap();
    let allocate = instance
        .get_typed_func::<u32, u32>(&mut store, "allocate_input")
        .unwrap();
    let free = instance
        .get_typed_func::<(u32, u32), ()>(&mut store, "free_input")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = create.call(&mut store, black_box(inputs::OFFSET)).unwrap();
    let length = inputs::LENGTH as u32;
    let buffer = allocate.call(&mut store, length).unwrap();
    let byte_length = inputs::LENGTH * std::mem::size_of::<u64>();
    let mut inputs = Box::new(inputs::Inputs::new());
    let preparation = preparing.elapsed();
    run.measure(loading, preparation, &mut inputs, |values| {
        // Transfer the current host buffer in both directions on every operation.
        let bytes =
            &mut memory.data_mut(&mut store)[buffer as usize..buffer as usize + byte_length];
        for (value, destination) in values.iter().zip(bytes.chunks_exact_mut(8)) {
            destination.copy_from_slice(&value.to_le_bytes());
        }
        apply
            .call(&mut store, (object, buffer, values.len() as u32))
            .unwrap();
        let bytes = &memory.data(&store)[buffer as usize..buffer as usize + byte_length];
        for (destination, bytes) in values.iter_mut().zip(bytes.chunks_exact(8)) {
            *destination = u64::from_le_bytes(bytes.try_into().unwrap());
        }
    });
    free.call(&mut store, (buffer, length)).unwrap();
    destroy.call(&mut store, object).unwrap();
}
