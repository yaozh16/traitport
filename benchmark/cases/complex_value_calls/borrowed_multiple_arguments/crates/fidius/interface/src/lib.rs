//! Fidius serializes two borrowed host field groups and decodes owned plugin arguments.

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait PluginTraitA: Send + Sync {
    fn inspect(&self, header: Header, payload: Payload) -> u64;
}

#[cfg(feature = "host")]
mod binding {
    use super::*;
    use fidius::{BufferStrategyKind, LoadedPlugin, PluginHandle};
    use fidius_host::loader::{load_library, validate_against_interface};
    use std::path::Path;

    pub fn load(path: &Path) -> LoadedPlugin {
        // Each benchmark image registers one implementation of this case's trait.
        let mut image = load_library(path).unwrap();
        let plugin = image.plugins.pop().expect("benchmark plugin");
        validate_against_interface(
            &plugin,
            Some(__fidius_PluginTraitA::PluginTraitA_INTERFACE_HASH),
            Some(BufferStrategyKind::PluginAllocated),
        )
        .unwrap();
        plugin
    }

    pub fn create(plugin: LoadedPlugin) -> PluginTraitAClient {
        PluginTraitAClient::from_handle(PluginHandle::from_loaded(plugin))
    }
}
#[cfg(feature = "host")]
pub use binding::{create, load};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Header {
    pub id: u64,
    pub title: String,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Payload {
    pub tags: Vec<String>,
    pub values: Vec<u64>,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Record {
    pub header: Header,
    pub payload: Payload,
}
