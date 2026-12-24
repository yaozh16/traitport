//! Bounded delivery through Rust trait objects.
mod timing;
use std::hint::black_box;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use timing::{Run, Stamp};
struct QueueSet {
    outputs: [SyncSender<u64>; 3],
    ready: Receiver<u64>,
    _full: Receiver<u64>,
}
impl Default for QueueSet {
    fn default() -> Self {
        let (a, ready) = sync_channel(1);
        let (b, full) = sync_channel(1);
        b.send(0).unwrap();
        let (c, closed) = sync_channel(1);
        drop(closed);
        Self {
            outputs: [a, b, c],
            ready,
            _full: full,
        }
    }
}
trait Delivery {
    fn deliver(&self, id: u64) -> u64;
}

impl Delivery for QueueSet {
    fn deliver(&self, id: u64) -> u64 {
        use std::sync::mpsc::TrySendError;
        let mut mask = 0;
        for tx in &self.outputs {
            mask = mask * 4
                + match tx.try_send(id) {
                    Ok(()) => 1,
                    Err(TrySendError::Full(_)) => 2,
                    Err(TrySendError::Disconnected(_)) => 3,
                };
        }
        mask ^ self.ready.try_recv().unwrap().rotate_left(8)
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = QueueSet::default();
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Delivery>(&service);
    let preparation = start.elapsed();
    // Try each bounded channel before draining the successful delivery.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = service.deliver(black_box(i));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
