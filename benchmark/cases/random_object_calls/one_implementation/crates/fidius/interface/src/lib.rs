//! Fidius contract shared by the host and plugin for this workload.

pub type CollectionConfig = (u64, u32);

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait PluginTraitA: Send + Sync {
    /// Base address of the collection's contiguous, eight-byte object states.
    fn state_base(&self) -> u64;
    fn call(&self, state: u64, input: u64) -> u64;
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

    pub fn create(factory: &LoadedPlugin, config: &CollectionConfig) -> PluginTraitAClient {
        // The collection handle shares the image loaded during binding.
        let plugin = LoadedPlugin {
            library: factory.library.clone(),
            info: factory.info.clone(),
            ..*factory
        };
        PluginTraitAClient::from_handle(
            PluginHandle::configure_from_loaded(plugin, config).unwrap(),
        )
    }
}
#[cfg(feature = "host")]
pub use binding::{create, load};
