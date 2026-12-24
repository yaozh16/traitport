//! Revision 1 bootstrap, exact interface descriptors and borrowed call arguments.

use core::{fmt, marker::PhantomData, slice};

/// Read-only wire view valid for the duration of a method or factory call.
/// Its C representation is an element pointer followed by a native-size length.
/// The pointer remains non-null and aligned for an empty slice. The receiving
/// image may read the elements only while the caller's shared borrow is live.
#[repr(C)]
pub struct Slice<'a, T> {
    ptr: *const T,
    len: usize,
    borrow: PhantomData<&'a [T]>,
}

impl<T> Copy for Slice<'_, T> {}
impl<T> Clone for Slice<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, T> Slice<'a, T> {
    #[inline]
    pub fn new(values: &'a [T]) -> Self {
        Self {
            ptr: values.as_ptr(),
            len: values.len(),
            borrow: PhantomData,
        }
    }

    #[inline]
    pub fn as_slice(self) -> &'a [T] {
        // new() borrows the original slice, including its aligned pointer for an empty slice.
        unsafe { slice::from_raw_parts(self.ptr, self.len) }
    }
}

/// Exclusive wire view consumed when the receiving adapter borrows the elements.
/// It has the same pointer-length layout as [Slice], with exclusive access to
/// the elements. Empty slices still require a non-null, aligned pointer.
///
/// ```compile_fail,E0382
/// use traitport::__private::SliceMut;
/// let mut buffer = [0];
/// let view = SliceMut::new(&mut buffer);
/// let first = view.into_slice();
/// let second = view.into_slice();
/// first[0] = second[0];
/// ```
#[repr(C)]
pub struct SliceMut<'a, T> {
    ptr: *mut T,
    len: usize,
    borrow: PhantomData<&'a mut [T]>,
}

impl<'a, T> SliceMut<'a, T> {
    #[inline]
    pub fn new(values: &'a mut [T]) -> Self {
        Self {
            ptr: values.as_mut_ptr(),
            len: values.len(),
            borrow: PhantomData,
        }
    }

    #[inline]
    pub fn into_slice(self) -> &'a mut [T] {
        // Construction moves an exclusive borrow into this non-copyable view.
        unsafe { slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

/// Supplies the optional batch directory without reserving a business method name.
pub trait BatchExport<Implementation> {
    const EXPORT: Export;
}

/// Supplies ordered folds for the same concrete implementation as the directory's factory.
pub trait FoldExport<Implementation> {
    const EXPORT: Export;
}

/// Supplies the table whose factory and shared methods exchange a provider-encoded u64.
pub trait U64StateExport<Implementation> {
    const EXPORT: Export;
}

/// One immutable entry in the bootstrap directory.
/// Both images must share the target data layout and C calling convention.
/// The descriptor identifies the exact table layout and method contracts.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Export {
    schema: *const u8,
    schema_len: usize,
    table: *const (),
}

// Export::new requires both targets to be immutable and available throughout image use.
unsafe impl Sync for Export {}

impl Export {
    /// Flatten static export groups without changing the revision 1 directory layout.
    #[doc(hidden)]
    pub const fn flatten<const N: usize>(groups: &[&[Self]]) -> [Self; N] {
        let mut output = [Self {
            schema: core::ptr::null(),
            schema_len: 0,
            table: core::ptr::null(),
        }; N];
        let mut group = 0;
        let mut next = 0;
        while group < groups.len() {
            let mut index = 0;
            while index < groups[group].len() {
                output[next] = groups[group][index];
                next += 1;
                index += 1;
            }
            group += 1;
        }
        assert!(next == N);
        output
    }
    /// # Safety
    /// `table` must point to the static C table described exactly by `schema`.
    pub const unsafe fn new(schema: &'static str, table: *const ()) -> Self {
        Self {
            schema: schema.as_ptr(),
            schema_len: schema.len(),
            table,
        }
    }
}

/// The value returned by the fixed C bootstrap function `traitport_root_v1`.
/// The entry point returns this C-layout pointer and native-size length by value.
#[repr(C)]
pub struct Root {
    exports: *const Export,
    len: usize,
}

impl Root {
    pub const fn new(exports: &'static [Export]) -> Self {
        Self {
            exports: exports.as_ptr(),
            len: exports.len(),
        }
    }

    /// Borrow the directory supplied by a linked provider or a custom image loader.
    ///
    /// # Safety
    /// The directory, descriptors and advertised tables must implement the revision 1
    /// contracts and remain valid throughout the returned borrow. Keep their code,
    /// data and any containing library image alive until all derived objects are dropped.
    ///
    /// The module cannot outlive the root borrow:
    /// ```compile_fail
    /// let root = traitport::Root::new(&[]);
    /// let module = unsafe { root.module() };
    /// drop(root);
    /// let _ = module.resolve("example");
    /// ```
    #[inline]
    pub unsafe fn module(&self) -> Module<'_> {
        // The caller owns the image lifetime, or uses permanently linked static data.
        Module {
            #[cfg(all(feature = "loader", target_has_atomic = "ptr"))]
            cache: None,
            exports: unsafe { slice::from_raw_parts(self.exports, self.len) },
        }
    }
}

/// Borrowed directory of the interfaces exported by one loaded library.
#[derive(Clone, Copy)]
pub struct Module<'lib> {
    #[cfg(all(feature = "loader", target_has_atomic = "ptr"))]
    cache: Option<&'lib crate::value::BindingCache>,
    exports: &'lib [Export],
}

impl<'lib> Module<'lib> {
    #[cfg(all(feature = "loader", target_has_atomic = "ptr"))]
    pub(crate) fn with_cache(mut self, cache: &'lib crate::value::BindingCache) -> Self {
        self.cache = Some(cache);
        self
    }

    /// # Safety
    /// T must identify the exact generated host interface. All tables returned
    /// by resolve must belong to this module's image until the image is unloaded.
    #[doc(hidden)]
    pub unsafe fn bind_image<T: 'static, const N: usize>(
        self,
        resolve: impl FnOnce() -> Result<crate::value::ValueBinding<'lib, N>, BindError>,
    ) -> Result<crate::value::ImageBinding<'lib, N>, BindError> {
        #[cfg(all(feature = "loader", target_has_atomic = "ptr"))]
        if let Some(cache) = self.cache {
            return unsafe { cache.bind::<T, N>(resolve) };
        }
        resolve().map(Into::into)
    }

    #[doc(hidden)]
    /// Match the complete descriptor before interpreting the returned table.
    /// Changes to method order, names, receivers, argument types or results
    /// require a different descriptor. Argument names and private state do not.
    pub fn resolve(self, schema: &'static str) -> Result<*const (), BindError> {
        for export in self.exports {
            // Compare the entire canonical descriptor before interpreting the table.
            if export.schema_len == schema.len()
                && unsafe { slice::from_raw_parts(export.schema, export.schema_len) }
                    == schema.as_bytes()
            {
                return Ok(export.table);
            }
        }
        Err(BindError { expected: schema })
    }
}

/// The module has no interface matching the requested binary contract.
#[derive(Debug)]
pub struct BindError {
    pub expected: &'static str,
}

impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "module has no compatible interface for {}",
            self.expected
        )
    }
}
impl core::error::Error for BindError {}
