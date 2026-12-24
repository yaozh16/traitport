//! Typed Fidius contract for record batch.

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Record {
    pub id: u64,
    pub paths: Vec<String>,
}

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait Operation: Send + Sync {
    fn inspect(&self, records: Vec<Record>) -> u64;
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

#[cfg(feature = "host")]
impl OperationClient {
    // Bincode encodes slices like vectors. Serialize the prepared window directly
    // and let Fidius decode the owning vector in the plugin.
    pub fn inspect_slice(&self, records: &[Record]) -> Result<u64, fidius::CallError> {
        self.handle()
            .call_method(__fidius_Operation::METHOD_INSPECT, &(records,))
    }
}
