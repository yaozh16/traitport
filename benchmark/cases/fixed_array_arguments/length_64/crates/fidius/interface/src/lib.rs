//! Fidius contract shared by the host and plugin for this workload.

// Serde's built-in fixed-array implementations stop at 32 elements.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FixedInput(#[serde(with = "serde_big_array::BigArray")] pub [u64; 64]);

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait PluginTraitA: Send + Sync {
    fn call(&self, input: FixedInput) -> u64;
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
