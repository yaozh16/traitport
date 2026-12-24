//! Keep negotiated tables at stable addresses for the lifetime of a loaded image.
use super::ValueBinding;
use crate::BindError;
use core::{any::TypeId, borrow::Borrow, ops::Deref, ptr::NonNull};
use std::sync::{Arc, Mutex};

// Store the ownership choice once per table. Dispatch uses the same offset for
// both paths and a handle still contains just the state and the table pointer.
#[repr(C)]
struct Entry<'lib, const N: usize> {
    value: ValueBinding<'lib, N>,
    shared: bool,
}

pub struct ImageBinding<'lib, const N: usize>(NonNull<Entry<'lib, N>>);

// The table is immutable. Either the image remains borrowed or the handle owns
// one strong reference. Only the metadata can cross threads, never object state.
unsafe impl<const N: usize> Send for ImageBinding<'_, N> where Entry<'static, N>: Send + Sync {}
unsafe impl<const N: usize> Sync for ImageBinding<'_, N> where Entry<'static, N>: Send + Sync {}

impl<'lib, const N: usize> From<ValueBinding<'lib, N>> for ImageBinding<'lib, N> {
    fn from(value: ValueBinding<'lib, N>) -> Self {
        // A raw Root or a separate transport adapter has no image cache.
        let node = Arc::new(Entry {
            value,
            shared: true,
        });
        Self(NonNull::new(Arc::into_raw(node).cast_mut()).unwrap())
    }
}

impl<'lib, const N: usize> ImageBinding<'lib, N> {
    #[inline]
    fn entry(&self) -> &Entry<'lib, N> {
        // Both constructors keep this allocation alive for the handle's full lifetime.
        unsafe { self.0.as_ref() }
    }
}

impl<'lib, const N: usize> Deref for ImageBinding<'lib, N> {
    type Target = ValueBinding<'lib, N>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.entry().value
    }
}

impl<'lib, const N: usize> Borrow<ValueBinding<'lib, N>> for ImageBinding<'lib, N> {
    #[inline]
    fn borrow(&self) -> &ValueBinding<'lib, N> {
        self
    }
}

impl<const N: usize> Clone for ImageBinding<'_, N> {
    #[inline]
    fn clone(&self) -> Self {
        if self.entry().shared {
            // Only pointers from Arc::into_raw have this flag. The source is live.
            unsafe { Arc::increment_strong_count(self.0.as_ptr()) }
        }
        Self(self.0)
    }
}

impl<const N: usize> Drop for ImageBinding<'_, N> {
    #[inline]
    fn drop(&mut self) {
        if self.entry().shared {
            // Balance exactly one conversion from Arc or one clone.
            unsafe { Arc::decrement_strong_count(self.0.as_ptr()) }
        }
    }
}

// Each slot owns a Box<Entry> of a different method count. Moving the directory
// leaves the allocations in place. Library drops every slot before unloading code.
struct Slot {
    ptr: NonNull<()>,
    release: unsafe fn(NonNull<()>),
}

// Only immutable Send + Sync entries are inserted, under the directory lock.
unsafe impl Send for Slot {}

impl Drop for Slot {
    fn drop(&mut self) {
        // The release function is paired with the exact box at insertion.
        unsafe { (self.release)(self.ptr) }
    }
}

impl Slot {
    // Erasing the borrow requires the cache to release this slot before the image.
    unsafe fn new<const N: usize>(value: ValueBinding<'_, N>) -> Self {
        unsafe fn release<const N: usize>(ptr: NonNull<()>) {
            unsafe { drop(Box::from_raw(ptr.cast::<Entry<'_, N>>().as_ptr())) }
        }
        let node = Box::new(Entry {
            value,
            shared: false,
        });
        Self {
            ptr: NonNull::new(Box::into_raw(node)).unwrap().cast(),
            release: release::<N>,
        }
    }
}

#[derive(Default)]
pub(crate) struct BindingCache(Mutex<Vec<(TypeId, Slot)>>);

impl BindingCache {
    // TypeId identifies the host contract, including its native adapters. Equal
    // plugin ids alone do not establish that two host declarations are compatible.
    fn lookup(&self, key: TypeId) -> Option<NonNull<()>> {
        let slots = self.0.lock().unwrap();
        let index = slots.binary_search_by_key(&key, |s| s.0).ok()?;
        Some(slots[index].1.ptr)
    }

    fn publish(&self, key: TypeId, candidate: Slot) -> NonNull<()> {
        let mut slots = self.0.lock().unwrap();
        match slots.binary_search_by_key(&key, |s| s.0) {
            Ok(index) => slots[index].1.ptr,
            Err(index) => {
                let ptr = candidate.ptr;
                slots.insert(index, (key, candidate));
                ptr
            }
        }
    }

    // The caller guarantees the resolved value belongs to the enclosing Library.
    pub(crate) unsafe fn bind<'lib, T: 'static, const N: usize>(
        &'lib self,
        resolve: impl FnOnce() -> Result<ValueBinding<'lib, N>, BindError>,
    ) -> Result<ImageBinding<'lib, N>, BindError> {
        let key = TypeId::of::<(T, [(); N])>();
        let ptr = match self.lookup(key) {
            Some(ptr) => ptr,
            // Do not call into a provider under the lock. A racing bind may
            // finish first, in which case publish drops the redundant candidate.
            None => self.publish(key, unsafe { Slot::new(resolve()?) }),
        };
        // Slots are never evicted, and the key fixes both the host type and N.
        Ok(ImageBinding(ptr.cast()))
    }
}
