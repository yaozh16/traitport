//! Worker round trip through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
type Message = (u64, std::sync::mpsc::SyncSender<u64>);
struct WorkerThread {
    tx: Option<std::sync::mpsc::Sender<Message>>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl Default for WorkerThread {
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
impl Drop for WorkerThread {
    fn drop(&mut self) {
        drop(self.tx.take());
        self.worker.take().unwrap().join().unwrap();
    }
}
impl WorkerThread {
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
    let service = WorkerThread::default();
    // Resolve each method once and keep the target opaque to the optimizer.
    let request = black_box(WorkerThread::request as fn(&WorkerThread, u64) -> u64);
    let preparation = start.elapsed();
    // Keep the worker alive but allocate a fresh reply channel per request.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let result = request(&service, black_box(i));
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
