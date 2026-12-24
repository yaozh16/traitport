//! Fidius implementation of try send.

use api::{__fidius_Operation, Operation};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};

struct Service {
    outputs: [SyncSender<u64>; 3],
    receivers: std::sync::Mutex<(Receiver<u64>, Receiver<u64>)>,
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
            receivers: std::sync::Mutex::new((ready, full)),
        }
    }
}

type Config = ();

impl Service {
    fn configure(_: Config) -> Self {
        Self::default()
    }
}

#[fidius::plugin_impl(Operation, config = Config)]
impl Operation for Service {
    fn deliver(&self, id: u64) -> u64 {
        use std::sync::mpsc::TrySendError;
        // The Fidius service is Sync. Keep the full channel alive without draining it.
        let receivers = self.receivers.lock().unwrap();
        let mut mask = 0;
        for tx in &self.outputs {
            mask = mask * 4
                + match tx.try_send(id) {
                    Ok(()) => 1,
                    Err(TrySendError::Full(_)) => 2,
                    Err(TrySendError::Disconnected(_)) => 3,
                };
        }
        mask ^ receivers.0.try_recv().unwrap().rotate_left(8)
    }
}

fidius::fidius_plugin_registry!();
