//! Native image ownership and the single bootstrap symbol lookup.

use crate::{__private::Root, Module};
use std::ffi::OsStr;

pub use libloading::Error as LoadError;

/// Owns the executable code and static data referenced by its bindings.
///
/// ```compile_fail,E0515
/// # fn main() {}
/// use traitport::{interface, Library};
/// #[interface(id = "example.rule", version = 1)]
/// trait Rule { fn create() -> Self; fn run(&self) -> u64; }
/// fn escape() -> RuleObject<'static> {
///     let image = unsafe { Library::open("./rule.so") }.unwrap();
///     RuleModule::bind(image.module()).unwrap().create()
/// }
/// ```
///
/// ```compile_fail,E0505
/// # fn main() {}
/// use traitport::{interface, Library};
/// #[interface(id = "example.rule", version = 1)]
/// trait Rule { fn create() -> Self; fn run(&self) -> u64; }
/// fn release(image: Library) {
///     let rule = RuleModule::bind(image.module()).unwrap().create();
///     let call = rule.bind_run();
///     drop(rule);
///     call();
/// }
/// ```
pub struct Library {
    root: Root,
    // Drop cached tables before unloading their provider.
    #[cfg(target_has_atomic = "ptr")]
    cache: crate::value::BindingCache,
    _image: libloading::Library,
}

impl Library {
    /// Open a native image and locate its versioned interface directory.
    ///
    /// # Safety
    /// The caller must trust the image and its dependencies, including native
    /// initializers and finalizers. An image defining `traitport_root_v1` must
    /// implement the revision 1 bootstrap and the contracts it advertises.
    /// Plugin threads, callbacks, TLS destructors and other external users of
    /// its code must be quiescent before the library is dropped.
    pub unsafe fn open(path: impl AsRef<OsStr>) -> Result<Self, LoadError> {
        let image = unsafe { libloading::Library::new(path)? };
        let entry = unsafe { image.get::<unsafe extern "C" fn() -> Root>(b"traitport_root_v1\0")? };
        let root = unsafe { entry() };
        Ok(Self {
            root,
            #[cfg(target_has_atomic = "ptr")]
            cache: Default::default(),
            _image: image,
        })
    }

    pub fn module(&self) -> Module<'_> {
        // The returned lifetime borrows the owner of both the directory and its image.
        let module = unsafe { self.root.module() };
        #[cfg(target_has_atomic = "ptr")]
        let module = module.with_cache(&self.cache);
        module
    }
}
