//! Retain and invoke the host's scoped callback from a separate plugin.
use dispatch_api::{Relay, RelayModule, RelayProvider};
use traitport::U64Callback;

struct Listener<'event>(U64Callback<'event>);

impl<'event> Relay<'event> for Listener<'event> {
    fn register(callback: U64Callback<'event>) -> Self {
        Self(callback)
    }

    fn submit(&self, request: u64) -> u64 {
        self.0.call(request)
    }
}

struct Listeners;

impl RelayProvider for Listeners {
    type Object<'event> = Listener<'event>;
}

traitport::export!(RelayModule => Listeners);
