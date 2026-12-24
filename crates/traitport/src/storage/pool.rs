//! Provider-local storage for heap objects that keep their addresses until destruction.
use crate::buffer::LayoutBuffer;
use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use core::{alloc::Layout, marker::PhantomData, mem::MaybeUninit};

/// Storage policy used by the generated heap factory and destructor.
///
/// # Safety
/// Store must return a unique, aligned and initialized T which stays in place until destroy.
/// Destroy must drop it once and release its slot in the same allocator.
pub unsafe trait HeapStorage<T> {
    fn store(value: T) -> *mut T;
    /// # Safety
    /// The pointer must be an outstanding object from this policy with no remaining borrows.
    unsafe fn destroy(object: *mut T);
}

pub struct Boxed;
unsafe impl<T> HeapStorage<T> for Boxed {
    fn store(value: T) -> *mut T {
        Box::into_raw(Box::new(value))
    }

    unsafe fn destroy(object: *mut T) {
        unsafe { drop(Box::from_raw(object)) }
    }
}

// Use the same process allocator as TraitPort containers for this provider's
// state only. The plugin keeps its own global allocator and panic handler.
pub struct Lightweight;

// SAFETY: each nonempty slot uses T's exact layout and is released by its
// creating provider. ZSTs use Box's aligned, allocation-free representation.
unsafe impl<T> HeapStorage<T> for Lightweight {
    fn store(value: T) -> *mut T {
        if size_of::<T>() == 0 {
            return Boxed::store(value);
        }
        let object = crate::data::Allocation::allocate(Layout::new::<T>()).cast::<T>();
        unsafe { object.write(value) };
        object
    }

    unsafe fn destroy(object: *mut T) {
        if size_of::<T>() == 0 {
            return unsafe { Boxed::destroy(object) };
        }
        unsafe { object.drop_in_place() };
        unsafe { crate::data::Allocation::deallocate(object.cast(), Layout::new::<T>()) };
    }
}

/// A storage marker selects the factory and destructor in the same heap table.
pub trait HeapExport<T, Storage: HeapStorage<T>> {
    const EXPORT: crate::abi::Export;
}

const MAX_BLOCK_BYTES: usize = 16 * 1024;
const INITIAL_SLOTS: usize = 16;

pub type HeapPool<T> = Pool<T, Vec<usize>>;
pub type IntrusiveHeapPool<T> = Pool<T, IntrusiveSlots>;

/// The provider serializes allocation metadata. Live T values belong to individual callers.
pub struct Pool<T, Slots> {
    blocks: BTreeMap<usize, Block<Slots>>,
    available: BTreeSet<usize>,
    next_capacity: usize,
    element: PhantomData<fn() -> T>,
}

impl<T, Slots: FreeSlots<T>> Pool<T, Slots> {
    pub const fn new() -> Self {
        Self {
            blocks: BTreeMap::new(),
            available: BTreeSet::new(),
            next_capacity: INITIAL_SLOTS,
            element: PhantomData,
        }
    }

    /// Allocate a slot. The caller owns its value and keeps the pool alive until release.
    pub fn store(&mut self, value: T) -> *mut T {
        let size = size_of::<T>();
        if size == 0 || size > MAX_BLOCK_BYTES / 2 {
            return Boxed::store(value);
        }
        let base = if let Some(&base) = self.available.first() {
            base
        } else {
            let slots = self.next_capacity.min(MAX_BLOCK_BYTES / size);
            let block = Block::new(Layout::array::<T>(slots).unwrap(), slots, Slots::new());
            let base = block.storage.as_ptr().addr();
            self.blocks.insert(base, block);
            self.available.insert(base);
            self.next_capacity = slots * 2;
            base
        };
        let block = self.blocks.get_mut(&base).unwrap();
        // Each entry corresponds to one previously returned slot in this block.
        let free = unsafe { block.free.take(&block.storage) };
        let slot = free.unwrap_or_else(|| {
            let slot = block.next;
            block.next += 1;
            slot
        });
        block.live += 1;
        if block.live == block.capacity {
            self.available.remove(&base);
        }
        // This unused slot has T's exact stride and alignment. No live slot is borrowed here.
        let object = unsafe { block.storage.as_ptr().cast::<T>().add(slot) };
        unsafe { object.write(value) };
        object
    }

    /// # Safety
    /// The caller must already have destroyed the T in this live slot from this pool.
    /// No borrow or access to the old object may survive this call.
    pub unsafe fn release(&mut self, object: *mut T) {
        let size = size_of::<T>();
        if size == 0 || size > MAX_BLOCK_BYTES / 2 {
            unsafe { drop(Box::from_raw(object.cast::<MaybeUninit<T>>())) };
            return;
        }
        // Use the address only as an ordered key. All storage pointers derive from the allocation.
        let (&base, block) = self.blocks.range_mut(..=object.addr()).next_back().unwrap();
        let was_full = block.live == block.capacity;
        block.live -= 1;
        if block.live == 0 {
            self.available.remove(&base);
            self.blocks.remove(&base);
            if self.blocks.is_empty() {
                // Static pools must release even the tree roots when an image becomes idle.
                *self = Self::new();
            }
        } else {
            let slot = (object.addr() - base) / size;
            // release requires that the object in this slot has already been destroyed.
            unsafe { block.free.put(slot, object) };
            if was_full {
                self.available.insert(base);
            }
        }
    }
}

struct Block<Slots> {
    storage: LayoutBuffer,
    capacity: usize,
    next: usize,
    live: usize,
    free: Slots,
}

// Moving this metadata never reads, moves or drops a caller's thread-bound value.
unsafe impl<Slots: Send> Send for Block<Slots> {}

impl<Slots> Block<Slots> {
    fn new(layout: Layout, capacity: usize, free: Slots) -> Self {
        Self {
            storage: LayoutBuffer::new(layout.size(), layout.align()),
            capacity,
            next: 0,
            live: 0,
            free,
        }
    }
}

/// Tracks slots returned to one block.
///
/// # Safety
/// Start empty. Each put must record its slot exactly once. Each take must remove and
/// return the most recently recorded slot, returning None only when no slots remain.
/// While a slot is recorded, its vacant bytes may be used to store this list.
pub unsafe trait FreeSlots<T> {
    fn new() -> Self;
    /// # Safety
    /// Storage must be the same live block for which all outstanding slots were returned.
    unsafe fn take(&mut self, storage: &LayoutBuffer) -> Option<usize>;
    /// # Safety
    /// Object is the already destroyed T at slot in that block. It may be returned only once.
    unsafe fn put(&mut self, slot: usize, object: *mut T);
}

unsafe impl<T> FreeSlots<T> for Vec<usize> {
    fn new() -> Self {
        Vec::new()
    }

    unsafe fn take(&mut self, _: &LayoutBuffer) -> Option<usize> {
        self.pop()
    }

    unsafe fn put(&mut self, slot: usize, _: *mut T) {
        self.push(slot);
    }
}

/// Links fit in a destroyed object only when its slot can hold a machine word.
pub enum IntrusiveSlots {
    InSlots(usize),
    External(Vec<usize>),
}

unsafe impl<T> FreeSlots<T> for IntrusiveSlots {
    fn new() -> Self {
        if size_of::<T>() >= size_of::<usize>() {
            Self::InSlots(usize::MAX)
        } else {
            Self::External(Vec::new())
        }
    }

    unsafe fn take(&mut self, storage: &LayoutBuffer) -> Option<usize> {
        match self {
            Self::InSlots(head) if *head == usize::MAX => None,
            Self::InSlots(head) => {
                let slot = *head;
                // put initialized this link after destruction. The slot may be unaligned.
                let object = unsafe { storage.as_ptr().cast::<T>().add(slot) };
                *head = unsafe { object.cast::<usize>().read_unaligned() };
                Some(slot)
            }
            Self::External(slots) => slots.pop(),
        }
    }

    unsafe fn put(&mut self, slot: usize, object: *mut T) {
        match self {
            Self::InSlots(head) => {
                // The block owns the vacant bytes until the next construction or block release.
                unsafe { object.cast::<usize>().write_unaligned(*head) };
                *head = slot;
            }
            Self::External(slots) => slots.push(slot),
        }
    }
}
