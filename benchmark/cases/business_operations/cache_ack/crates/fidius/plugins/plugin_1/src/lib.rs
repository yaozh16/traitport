//! Fidius implementation of cache ack.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn submit(&self, keys: Vec<String>, id: u64) -> Option<Result<u64, u64>> {
        let digest = keys
            .iter()
            .fold(id, |h, s| h.rotate_left(7) ^ s.as_bytes()[0] as u64);
        match id % 8 {
            0 => None,
            1 => Some(Err(digest)),
            _ => Some(Ok(digest)),
        }
    }
}

fidius::fidius_plugin_registry!();
