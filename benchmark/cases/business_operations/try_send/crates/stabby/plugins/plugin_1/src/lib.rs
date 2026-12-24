//! Stabby implementation of try send.
use api::Operation;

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
impl Operation for Service {
    extern "C" fn deliver(&self, id: u64) -> u64 {
        use std::sync::mpsc::TrySendError;
        let mut mask = 0;
        for tx in &self.outputs {
            mask = mask * 4
                + match tx.try_send(id) {
                    Ok(()) => 1,
                    Err(TrySendError::Full(_)) => 2,
                    Err(TrySendError::Disconnected(_)) => 3,
                };
        }
        mask ^ self.ready.try_recv().unwrap().rotate_left(8)
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
