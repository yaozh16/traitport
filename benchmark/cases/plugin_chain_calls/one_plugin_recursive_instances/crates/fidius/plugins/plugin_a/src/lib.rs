//! Each plugin instance creates its child through the supplied library path.
use api::Config;
use api::{__fidius_PluginTraitA, PluginTraitA};

#[path = "../../../../../layer.rs"]
mod layer;
use layer::{Input, Layer};
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

struct PluginA(Layer<api::PluginTraitAClient>);

impl PluginA {
    fn configure(config: Config) -> Self {
        Self(Layer::new(
            config.depth,
            config.seed,
            |remaining, next_seed| {
                let factory = api::load(Path::new(OsStr::from_bytes(&config.path)));
                api::create(
                    factory,
                    &Config {
                        depth: remaining,
                        path: config.path,
                        seed: next_seed,
                    },
                )
            },
        ))
    }
    fn evaluate(&self, input: &Input) -> u64 {
        self.0
            .call(input, |child, input| child.call(input).unwrap())
    }
}

#[fidius::plugin_impl(PluginTraitA, config = Config)]
impl PluginTraitA for PluginA {
    fn call(&self, input: [u64; 2]) -> u64 {
        self.evaluate(&input)
    }
}

fidius::fidius_plugin_registry!();
