//! Fidius implementation of drain gate.

use api::{__fidius_Operation, Operation};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
struct Service {
    index: AtomicUsize,
}

type Config = ();

impl Service {
    fn configure(_: Config) -> Self {
        Self::default()
    }
}

#[fidius::plugin_impl(Operation, config = Config)]
impl Operation for Service {
    fn active(&self) -> usize {
        (self.index.fetch_add(1, Ordering::Relaxed).wrapping_add(1) >> 1) & 1
    }
    fn pending(&self) -> bool {
        self.index.load(Ordering::Relaxed) & 1 != 0
    }
}

fidius::fidius_plugin_registry!();
