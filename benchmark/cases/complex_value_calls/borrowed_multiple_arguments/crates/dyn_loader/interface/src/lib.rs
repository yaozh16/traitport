//! Native Rust trait shared by this case's host and plugin libraries.
use dyn_loader::{NativeModule, SafeArcDyn};
use std::{ops::Deref, path::Path, sync::Arc};

pub use dyn_loader::AbiStableDynRef;

pub type Factory = dyn Fn() -> Object;

pub struct Header {
    pub id: u64,
    pub title: String,
}
pub struct Payload {
    pub tags: Vec<String>,
    pub values: Vec<u64>,
}
pub struct Record {
    pub header: Header,
    pub payload: Payload,
}

pub trait PluginTraitA {
    fn inspect(&self, header: &Header, payload: &Payload) -> u64;
}

/// Export the case's factory through dyn-loader's native entry point.
pub fn export(factory: Arc<Factory>) -> AbiStableDynRef {
    SafeArcDyn::from_arc(factory).into_abi()
}

/// Bind a trusted benchmark plugin built with the same interface and Rust toolchain.
///
/// # Safety
/// The library at `path` must export this case's `Factory` at `benchmark_factory`.
pub unsafe fn load(path: &Path) -> &'static Factory {
    let module = unsafe { NativeModule::<Factory>::load(path, b"benchmark_factory\0") }
        .unwrap_or_else(|error| panic!("bind {}: {error:#}", path.display()));
    // Each sample owns its loaded images until exit, including nested plugins' release code.
    Box::leak(Box::new(module)).trait_ref()
}

pub struct Object(SafeArcDyn<dyn PluginTraitA>);

impl Object {
    pub fn new(plugin: impl PluginTraitA + 'static) -> Self {
        Self(SafeArcDyn::from_arc(Arc::new(plugin)))
    }
}

impl Deref for Object {
    type Target = dyn PluginTraitA;

    fn deref(&self) -> &Self::Target {
        // Construction fixes the trait type and load keeps its vtable and release callback mapped.
        unsafe { self.0.trait_ref() }
    }
}
