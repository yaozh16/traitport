//! Public contract and image binding for this case and implementation only.
#[traitport::interface(
    id = "org.traitport.benchmark.object_lifecycle.create_call_drop_owned_fields",
    version = 1
)]
pub trait PluginTraitA {
    fn create(seed: u64) -> Self;
    fn call(&self, input: u64) -> u64;
}
pub type Object = PluginTraitAObject<'static>;
pub type Factory = PluginTraitAModule<'static>;
pub fn load(path: &std::path::Path) -> Factory {
    // Images stay loaded until process exit; objects and callbacks never outlive code.
    let image = Box::leak(Box::new(unsafe { traitport::Library::open(path) }.unwrap()));
    PluginTraitAModule::bind(image.module()).unwrap()
}
