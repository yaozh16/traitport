//! Deliver four increments, reset on retry, then deliver eight increments. Final response is separate. Isolate ordering without transport waits.

mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

#[derive(Default)]
struct View {
    visible: u64,
    discarded: u64,
}

#[derive(Default)]
struct Callback(std::sync::Mutex<View>);

impl api::Visitor for Callback {
    fn visit(&self, frame: Option<[u8; 8]>) -> bool {
        let mut view = self.0.lock().unwrap();
        if let Some(bytes) = frame {
            view.visible = view.visible.rotate_left(5) ^ u64::from_le_bytes(bytes);
        } else {
            view.discarded = std::mem::take(&mut view.visible);
        }
        true
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let plugin = api::load(
        &run.directory
            .join("libbusiness_operations_stream_reset_fidius_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let visitor = std::sync::Arc::new(Callback::default());
    assert!(api::VisitorBinding::bind_plugin(&plugin, visitor.clone()).unwrap());
    let service = api::create(plugin);
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            // Never retain the view lock across a reentrant Fidius call.
            let last = service.stream(&black_box(i)).unwrap();
            let view = std::mem::take(&mut *visitor.0.lock().unwrap());
            let result = last ^ view.visible ^ view.discarded.rotate_left(17);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
