//! Fidius contract shared by the host and plugin for this workload.

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait PluginTraitA: Send + Sync {
    fn call(&self, input: u64) -> u64;
}

#[cfg(feature = "host")]
mod binding {
    use super::__fidius_PluginTraitA;
    use fidius::{BufferStrategyKind, LoadedPlugin};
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
}
#[cfg(feature = "host")]
pub use binding::load;
