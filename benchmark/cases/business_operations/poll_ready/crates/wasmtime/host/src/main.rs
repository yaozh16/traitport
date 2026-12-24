//! Poll the Unix socket owned by a guest instance through Wasmtime imports.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Caller, Engine, Linker, Module, Store};

use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;

// One pair lives in the instance's store until the measured loop has ended.
#[derive(Default)]
struct Sockets(Option<(UnixStream, UnixStream)>);
impl Sockets {
    fn read_socket(&self, handle: u32) -> &UnixStream {
        assert_eq!(handle, 1);
        &self.0.as_ref().unwrap().0
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("business_operations_poll_ready_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, Sockets::default());
    let mut linker = Linker::new(&engine);
    linker
        .func_wrap(
            "host",
            "socket_pair",
            |mut caller: Caller<'_, Sockets>| -> u32 {
                caller.data_mut().0 = Some(UnixStream::pair().unwrap());
                1
            },
        )
        .unwrap();
    linker
        .func_wrap(
            "host",
            "write_byte",
            |mut caller: Caller<'_, Sockets>, value: u32| {
                caller
                    .data_mut()
                    .0
                    .as_mut()
                    .unwrap()
                    .1
                    .write_all(&[value as u8])
                    .unwrap();
            },
        )
        .unwrap();
    linker
        .func_wrap(
            "host",
            "read_byte",
            |caller: Caller<'_, Sockets>, handle: u32| -> u32 {
                let mut byte = [0];
                caller
                    .data()
                    .read_socket(handle)
                    .read_exact(&mut byte)
                    .unwrap();
                byte[0] as u32
            },
        )
        .unwrap();
    let instance = linker.instantiate(&mut store, &module).unwrap();
    let create = instance
        .get_typed_func::<(), ()>(&mut store, "create")
        .unwrap();
    let descriptor = instance
        .get_typed_func::<(), u32>(&mut store, "descriptor")
        .unwrap();
    let signal = instance
        .get_typed_func::<(), ()>(&mut store, "signal")
        .unwrap();
    let drain = instance
        .get_typed_func::<(), u64>(&mut store, "drain")
        .unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    create.call(&mut store, ()).unwrap();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            if i % 2 == 1 {
                signal.call(&mut store, ()).unwrap();
            }
            let handle = descriptor.call(&mut store, ()).unwrap();
            // Resolve only the read capability. The guest cannot choose an arbitrary host FD.
            let mut fd = libc::pollfd {
                fd: store.data().read_socket(handle).as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            let ready = unsafe { libc::poll(&mut fd, 1, 0) };
            assert!(ready >= 0);
            let result = if ready == 1 {
                assert_eq!(fd.revents, libc::POLLIN);
                drain.call(&mut store, ()).unwrap()
            } else {
                0
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
