//! Keep a ready, full and disconnected queue in one guest instance.
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
pub struct Queues {
    outputs: [SyncSender<u64>; 3],
    ready: Receiver<u64>,
    _full: Receiver<u64>,
}
#[no_mangle]
pub extern "C" fn create() -> *mut Queues {
    let (a, ready) = sync_channel(1);
    let (b, full) = sync_channel(1);
    b.try_send(0).unwrap();
    let (c, closed) = sync_channel(1);
    drop(closed);
    Box::into_raw(Box::new(Queues {
        outputs: [a, b, c],
        ready,
        _full: full,
    }))
}

#[no_mangle]
pub unsafe extern "C" fn deliver(service: *const Queues, id: u64) -> u64 {
    // All operations are nonblocking, including the drain of the successful queue.
    let service = unsafe { &*service };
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
pub unsafe extern "C" fn destroy(service: *mut Queues) {
    drop(unsafe { Box::from_raw(service) });
}
