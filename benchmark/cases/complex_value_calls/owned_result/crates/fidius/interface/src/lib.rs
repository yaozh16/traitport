//! Fidius contract shared by the host and plugin for this workload.

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait PluginTraitA: Send + Sync {
    fn build(&self, request: u64) -> Report;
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

    pub fn create(plugin: LoadedPlugin, seed: &u64) -> PluginTraitAClient {
        PluginTraitAClient::from_handle(PluginHandle::configure_from_loaded(plugin, seed).unwrap())
    }
}
#[cfg(feature = "host")]
pub use binding::{create, load};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Report {
    pub id: u64,
    pub title: String,
    pub tags: Vec<String>,
    pub values: Vec<u64>,
}
