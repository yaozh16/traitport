//! Typed Fidius contract for stream reset.

// An empty frame marks readiness or reset, each data frame holds exactly one row.
#[fidius::host_interface(version = 1)]
pub trait Visitor: Send + Sync {
    fn visit(&self, frame: Option<[u8; 8]>) -> bool;
}

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait Operation: Send + Sync {
    fn stream(&self, seed: u64) -> u64;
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
        OperationClient::from_handle(PluginHandle::configure_from_loaded(plugin, &()).unwrap())
    }
}

#[cfg(feature = "host")]
pub use binding::{create, load};
