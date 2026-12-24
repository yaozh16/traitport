//! Distinguish accepted, full and disconnected queues without blocking.
use std::ffi::c_void;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
struct Service {
    outputs: [SyncSender<u64>; 3],
    ready: Receiver<u64>,
    _full: Receiver<u64>,
}

impl Default for Service {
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

extern "C" fn create() -> *mut c_void {
    Box::into_raw(Box::new(Service::default())).cast()
}

unsafe extern "C" fn destroy(handle: *mut c_void) {
    // Only this image recovers the allocation created by its factory.
    unsafe { drop(Box::from_raw(handle.cast::<Service>())) };
}

// Each entry borrows the handle until it returns. Calls are serialized by the host.
unsafe extern "C" fn deliver(handle: *mut c_void, id: u64) -> u64 {
    let service = unsafe { &*handle.cast::<Service>() };

    use std::sync::mpsc::TrySendError;
    let mut mask = 0;
    for tx in &service.outputs {
        mask = mask * 4
            + match tx.try_send(id) {
                Ok(()) => 1,
                Err(TrySendError::Full(_)) => 2,
                Err(TrySendError::Disconnected(_)) => 3,
            };
    }
    mask ^ service.ready.try_recv().unwrap().rotate_left(8)
}

#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    destroy,
    deliver,
};
