//! Keep the worker alive across calls and allocate a fresh reply channel per request.
use std::ffi::c_void;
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

extern "C" fn create() -> *mut c_void {
    Box::into_raw(Box::new(Service::default())).cast()
}

unsafe extern "C" fn destroy(handle: *mut c_void) {
    // Only this image recovers the allocation created by its factory.
    unsafe { drop(Box::from_raw(handle.cast::<Service>())) };
}

// Each entry borrows the handle until it returns. Calls are serialized by the host.
unsafe extern "C" fn request(handle: *mut c_void, id: u64) -> u64 {
    let service = unsafe { &*handle.cast::<Service>() };

    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    service.tx.as_ref().unwrap().send((id, tx)).unwrap();
    rx.recv().unwrap()
}

#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    destroy,
    request,
};
