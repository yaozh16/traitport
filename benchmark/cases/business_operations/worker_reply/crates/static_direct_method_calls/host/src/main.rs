mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
type Message = (u64, std::sync::mpsc::SyncSender<u64>);
struct Service1 {
    tx: Option<std::sync::mpsc::Sender<Message>>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl Default for Service1 {
    fn default() -> Self {
        let (tx, rx) = std::sync::mpsc::channel::<Message>();
        let worker = std::thread::spawn(move || {
            for (id, reply) in rx {
                reply.send(id.rotate_left(7)).unwrap();
            }
        });
        Self {
            tx: Some(tx),
            worker: Some(worker),
        }
    }
}
impl Drop for Service1 {
    fn drop(&mut self) {
        drop(self.tx.take());
        self.worker.take().unwrap().join().unwrap();
    }
}
impl Service1 {
    fn request(&self, id: u64) -> u64 {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        self.tx.as_ref().unwrap().send((id, tx)).unwrap();
        rx.recv().unwrap()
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
            let result = service.request(black_box(i));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
