//! Deliver a ready marker and 64 of 64 binary rows to a synchronous visitor. Include the stopping row.

mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

#[derive(Default)]
struct Scan {
    seen: usize,
    hash: u64,
    calls: usize,
    limit: usize,
}

#[derive(Default)]
struct Callback(std::sync::Mutex<Scan>);

impl api::Visitor for Callback {
    fn visit(&self, frame: Option<[u8; 8]>) -> bool {
        let mut state = self.0.lock().unwrap();
        state.calls += 1;
        if let Some(bytes) = frame {
            state.seen += 1;
            state.hash = state.hash.rotate_left(7) ^ u64::from_le_bytes(bytes);
        } else {
            state.hash = 1;
        }
        state.seen < state.limit
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let plugin = api::load(
        &run.directory
            .join("libbusiness_operations_scan_all_fidius_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let visitor = std::sync::Arc::new(Callback::default());
    assert!(api::VisitorBinding::bind_plugin(&plugin, visitor.clone()).unwrap());
    let service = api::create(plugin);
    // A limit of zero rejects the initial readiness marker.
    assert_eq!(service.scan(&1).unwrap(), 0);
    assert_eq!(visitor.0.lock().unwrap().calls, 1);
    let empty = || Scan {
        limit: 64,
        ..Scan::default()
    };
    *visitor.0.lock().unwrap() = empty();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            // Reset the visitor for the next scan after the last callback returns.
            let n = service.scan(&black_box(i)).unwrap();
            let state = std::mem::replace(&mut *visitor.0.lock().unwrap(), empty());
            let result = state.hash ^ (n as u64).rotate_left(23) ^ state.seen as u64;
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
