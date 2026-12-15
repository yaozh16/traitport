use api::*;
type Message = (u64, std::sync::mpsc::SyncSender<u64>);
struct Service {
    tx: Option<std::sync::mpsc::Sender<Message>>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl Default for Service {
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
impl Drop for Service {
    fn drop(&mut self) {
        drop(self.tx.take());
        self.worker.take().unwrap().join().unwrap();
    }
}
impl Operation for Service {
    fn request(&self, id: u64) -> u64 {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        self.tx.as_ref().unwrap().send((id, tx)).unwrap();
        rx.recv().unwrap()
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
