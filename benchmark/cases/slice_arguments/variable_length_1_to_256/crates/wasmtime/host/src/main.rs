//! Measure host-to-Wasm calls with compilation and binding outside the timed loop.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Engine, Instance, Module, Store};
fn main() {
    let run = Run::from_args();
    let loading = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("slice_arguments_variable_length_1_to_256_wasmtime_plugin_a.wasm"),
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
    let call = instance
        .get_typed_func::<(u32, u32, u32), u64>(&mut store, "call")
        .unwrap();
    let allocate = instance
        .get_typed_func::<(), u32>(&mut store, "allocate_input")
        .unwrap();
    let free = instance
        .get_typed_func::<u32, ()>(&mut store, "free_input")
        .unwrap();
    let memory = instance.get_memory(&mut store, "memory").unwrap();
    let loading = loading.elapsed();
    let preparing = Stamp::now();
    let object = create.call(&mut store, black_box(17)).unwrap();
    let buffer = allocate.call(&mut store, ()).unwrap();
    #[repr(align(64))]
    struct Inputs([u64; 256]);
    let inputs = Box::new(Inputs(std::array::from_fn(|i| i as u64 * 7919 + 31)));
    let preparation = preparing.elapsed();
    // Keep the dependent loop in the host: every iteration crosses the Wasm boundary.
    run.measure(loading, preparation, |iterations| {
        let mut previous_result = black_box(0x1234_5678_9abc_def0u64);
        for i in 0..iterations {
            let length = ((previous_result >> 8) as usize & 255) + 1;
            let input = &inputs.0[..length];
            // Encode little-endian u64 values into the reusable guest buffer inside timing.
            let bytes = &mut memory.data_mut(&mut store)
                [buffer as usize..buffer as usize + std::mem::size_of_val(input)];
            for (value, destination) in input.iter().zip(bytes.chunks_exact_mut(8)) {
                destination.copy_from_slice(&value.to_le_bytes());
            }
            previous_result = call
                .call(&mut store, (object, buffer, length as u32))
                .unwrap()
                ^ previous_result.rotate_left(7)
                ^ i;
        }
        black_box(previous_result)
    });
    free.call(&mut store, buffer).unwrap();
    destroy.call(&mut store, object).unwrap();
}
