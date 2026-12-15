mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
pub struct Event {
    pub id: u64,
    pub bytes: Vec<u8>,
}
#[derive(Default)]
struct Service1;
impl Service1 {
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
    let service = Service1::default();
    let preparation = start.elapsed();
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
