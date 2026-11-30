//! Fidius contract shared by the host and plugin for this workload.

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait PluginTraitA: Send + Sync {
    fn call(&self, input: Vec<u64>) -> u64;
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

#[cfg(feature = "host")]
impl PluginTraitAClient {
    pub fn call_slice(&self, input: &[u64]) -> Result<u64, fidius::CallError> {
        // Slices and Vec use the same sequence encoding. Serialize the host's
        // borrowed window directly; the Fidius shim decodes it into a Vec.
        self.handle()
            .call_method(__fidius_PluginTraitA::METHOD_CALL, &(input,))
    }
}
