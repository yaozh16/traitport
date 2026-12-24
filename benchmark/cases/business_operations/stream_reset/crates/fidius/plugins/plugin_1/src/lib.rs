//! Fidius implementation of stream reset.

use api::{__fidius_Operation, Operation};

struct Service {
    visitor: api::VisitorClient,
}

impl Default for Service {
    fn default() -> Self {
        Self {
            visitor: api::VisitorClient::bound().unwrap(),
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
    fn stream(&self, seed: u64) -> u64 {
        for j in 0..4 {
            if !self.visitor.visit(&Some((seed + j).to_le_bytes())).unwrap() {
                return 0;
            }
        }
        if !self.visitor.visit(&None).unwrap() {
            return 0;
        }
        for j in 0..8 {
            if !self
                .visitor
                .visit(&Some((seed + j + 17).to_le_bytes()))
                .unwrap()
            {
                return 0;
            }
        }
        seed + 24
    }
}

fidius::fidius_plugin_registry!();
