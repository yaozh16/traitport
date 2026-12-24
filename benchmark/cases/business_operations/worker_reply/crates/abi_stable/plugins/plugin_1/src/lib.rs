//! Keep the worker alive across calls and allocate a fresh reply channel per request.
use abi_stable::prefix_type::PrefixTypeTrait;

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

impl api::Operation for Service {
    fn request(&self, id: u64) -> u64 {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        self.tx.as_ref().unwrap().send((id, tx)).unwrap();
        rx.recv().unwrap()
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service::default(), abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
