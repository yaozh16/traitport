//! Consume event through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct Event {
    id: u64,
    bytes: Vec<u8>,
}
struct EventLog;
trait EventSink {
    fn append(&self, event: Event) -> Result<u64, u64>;
}

impl EventSink for EventLog {
    fn append(&self, event: Event) -> Result<u64, u64> {
        if event.id % 8 == 0 {
            Err(event.id)
        } else {
            Ok(event
                .bytes
                .iter()
                .fold(event.id, |a, &b| a.wrapping_add(b as u64)))
        }
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = EventLog;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn EventSink>(&service);
    let preparation = start.elapsed();
    // Build and transfer each payload inside the timed loop.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let event = Event {
                id: i,
                bytes: (0..[8, 32, 128, 512][i as usize % 4])
                    .map(|j| (i + j) as u8)
                    .collect(),
            };
            let result = match service.append(black_box(event)) {
                Ok(n) => n,
                Err(id) => !id,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
