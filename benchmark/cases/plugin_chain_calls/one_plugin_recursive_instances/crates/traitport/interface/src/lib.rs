//! Public contract and image binding for this case and implementation only.
#[traitport::interface(
    id = "org.traitport.benchmark.plugin_chain_calls.one_plugin_recursive_instances",
    version = 1
)]
pub trait PluginTraitA {
    fn create(depth: u32, path: &[u8], seed: u64) -> Self;
    fn call(&self, input: &[u64; 2]) -> u64;
}
pub type Object = PluginTraitAHeapObject<'static>;
pub type Factory = PluginTraitAHeapModule<'static>;
pub fn load(path: &std::path::Path) -> Factory {
    // Images stay loaded until process exit; objects and callbacks never outlive code.
    let image = Box::leak(Box::new(unsafe { traitport::Library::open(path) }.unwrap()));
    PluginTraitAHeapModule::try_from(image.module()).unwrap()
}

/// Construct an instance in the selected image and pass along the path for its child.
pub fn create(factory: Factory, depth: u32, path: &[u8], seed: u64) -> Object {
    factory.create(depth, path, seed)
}
