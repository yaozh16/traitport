//! Run the Wasm service on one worker and make a fresh reply channel per request.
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
            .join("business_operations_worker_reply_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).unwrap();
    let respond = instance
        .get_typed_func::<u64, u64>(&mut store, "respond")
        .unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    type Message = (u64, std::sync::mpsc::SyncSender<u64>);
    let (requests, incoming) = std::sync::mpsc::channel::<Message>();
    // Wasm does not spawn threads. Move the store to its persistent native worker.
    let worker = std::thread::spawn(move || {
        for (id, reply) in incoming {
            let answer = respond.call(&mut store, id).unwrap();
            reply.send(answer).unwrap();
        }
    });
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let (reply, result) = std::sync::mpsc::sync_channel(1);
            requests.send((black_box(i), reply)).unwrap();
            let result = result.recv().unwrap();
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
    drop(requests);
    worker.join().unwrap();
}
