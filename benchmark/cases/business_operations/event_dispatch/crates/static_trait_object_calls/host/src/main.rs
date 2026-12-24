//! Validate before dispatch through Rust trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct EventHandler;
trait Handler {
    fn handle(&self, id: u64, fields: u64) -> u64;
}

impl Handler for EventHandler {
    fn handle(&self, id: u64, fields: u64) -> u64 {
        id.rotate_left(7) ^ fields
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = EventHandler;
    // Keep the concrete type behind a borrowed trait object for both loops.
    let service = black_box::<&dyn Handler>(&service);
    // Keep all lookup bytes in one aligned block, independent of the linker's literal placement.
    #[repr(align(16))]
    struct EventNames([u8; 13]);
    static NAMES: EventNames = EventNames(*b"startendother");
    let names = std::str::from_utf8(&NAMES.0).unwrap();
    let (start_name, end_name, other) = (&names[..5], &names[5..8], &names[8..]);
    let registry =
        std::collections::BTreeMap::from([(start_name, (1u64, 1u64)), (end_name, (2, 3))]);
    let requests = [start_name, end_name, other, end_name];
    let preparation = start.elapsed();
    // Reject invalid events before dispatch to the handler.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let name = black_box(requests[i as usize % 4]);
            let fields = black_box([1, 1, 3, 3][i as usize % 4]);
            let result = match registry.get(name) {
                None => 11,
                Some(&(id, required)) if fields & required == required => {
                    service.handle(id, fields)
                }
                Some(_) => 12,
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
