//! Typed Fidius contract for event move.

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Event {
    pub id: u64,
    pub bytes: Vec<u8>,
}

// A rejected event is a business outcome, distinct from a failed Fidius call.
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Receipt {
    Appended(u64),
    Rejected(u64),
}

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait Operation: Send + Sync {
    fn append(&self, event: Event) -> Receipt;
}

#[cfg(feature = "host")]
mod binding {
    use super::*;
    use fidius::{BufferStrategyKind, LoadedPlugin, PluginHandle};
    use fidius_host::loader::{load_library, validate_against_interface};

    pub fn load(path: &std::path::Path) -> LoadedPlugin {
        // Bind the only plugin registered by this case's native library.
        let mut image = load_library(path).unwrap();
        let plugin = image.plugins.pop().expect("benchmark plugin");
        validate_against_interface(
            &plugin,
            Some(__fidius_Operation::Operation_INTERFACE_HASH),
            Some(BufferStrategyKind::PluginAllocated),
        )
        .unwrap();
        plugin
    }

    pub fn create(plugin: LoadedPlugin) -> OperationClient {
        OperationClient::from_handle(PluginHandle::from_loaded(plugin))
    }
}

#[cfg(feature = "host")]
pub use binding::{create, load};
