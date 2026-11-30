//! Framework adapter for this implementation's in-place update workload.
mod business;
use api::{__fidius_PluginTraitA, PluginTraitA};
use business::Calibration;
impl Calibration {
    fn configure(offset: u64) -> Self {
        Self::new(offset)
    }
}
#[fidius::plugin_impl(PluginTraitA, config = u64)]
impl PluginTraitA for Calibration {
    fn apply(&self, mut input: Vec<u64>) -> Vec<u64> {
        self.update(&mut input);
        input
    }
}
fidius::fidius_plugin_registry!();
