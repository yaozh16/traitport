//! Typed Fidius contract for transaction finish.

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait Operation: Send + Sync {
    fn begin(&self, id: u64) -> bool;
    fn stage(&self, x: u64);
    fn finish(&self, id: u64, commit: bool) -> u64;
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
