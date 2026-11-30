//! Public contract and image binding for this case and implementation only.
#[traitport::interface(
    id = "org.traitport.benchmark.plugin_chain_calls.four_plugins_scalar_input",
    version = 1
)]
pub trait PluginTraitA {
    fn create(seed: u64, directory: &[u8]) -> Self;
    fn call(&self, input: u64) -> u64;
}
pub type Object = PluginTraitAHeapObject<'static>;
pub type Factory = PluginTraitAHeapModule<'static>;
pub fn load(path: &std::path::Path) -> Factory {
    // Images stay loaded until process exit; objects and callbacks never outlive code.
    let image = Box::leak(Box::new(unsafe { traitport::Library::open(path) }.unwrap()));
    PluginTraitAHeapModule::try_from(image.module()).unwrap()
}
