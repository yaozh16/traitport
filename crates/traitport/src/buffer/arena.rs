//! Host-owned storage that scoped plugin factories can share with downstream providers.
use super::blocks::Blocks;
use core::{alloc::Layout, cell::RefCell, marker::PhantomData};

/// Holds stable storage for a group of plugin states. Dropping the arena releases its blocks.
#[derive(Default)]
pub struct StateArena {
    blocks: RefCell<Blocks>,
}

impl StateArena {
    pub fn new() -> Self {
        Self::default()
    }
}

type Allocate = unsafe extern "C" fn(*const (), usize, usize) -> *mut ();

/// Lends arenas while the native image containing the allocation callback is in use.
pub struct StateRegions {
    allocate: Allocate,
}

impl StateRegions {
    /// Enter a scope in the image supplying the allocation callback.
    pub fn scope<R>(run: impl FnOnce(&Self) -> R) -> R {
        unsafe extern "C" fn allocate(context: *const (), size: usize, align: usize) -> *mut () {
            // bind() borrows this arena and the native code source for the same lifetime.
            let arena = unsafe { &*context.cast::<StateArena>() };
            let layout = Layout::from_size_align(size, align).expect("invalid plugin state layout");
            arena.blocks.borrow_mut().allocate(layout)
        }
        run(&Self { allocate })
    }

    /// Lend these blocks to a scoped factory on this thread.
    pub fn bind<'a>(&'a self, arena: &'a StateArena) -> StateRegion<'a> {
        StateRegion {
            context: core::ptr::from_ref(arena).cast(),
            allocate: self.allocate,
            borrow: PhantomData,
        }
    }
}

/// A thread-bound allocation source passed by value to a scoped factory and its children.
///
/// The `traitport.state-region@1` layout is an opaque context pointer followed by
/// a C allocator taking context, byte size and alignment. It must return a
/// distinct writable, aligned range for each nonempty allocation. Zero-sized
/// states still require a non-null, aligned pointer. Null signals allocation
/// failure and invokes the receiving adapter's allocation error handler.
///
/// Keep the context, callback code and blocks live throughout the borrow.
/// Each provider destroys its own state once. The arena releases the backing
/// blocks after all state handles have been dropped. Calls stay on this thread.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct StateRegion<'a> {
    context: *const (),
    allocate: Allocate,
    borrow: PhantomData<&'a StateArena>,
}

/// Place the factory result in the region; the generated handle owns its destruction.
pub fn store_in_region<T>(region: StateRegion<'_>, value: T) -> *mut () {
    let layout = Layout::new::<T>();
    // The native source returns unique aligned storage valid throughout the region borrow.
    let state = unsafe { (region.allocate)(region.context, layout.size(), layout.align()) };
    if state.is_null() {
        alloc::alloc::handle_alloc_error(layout);
    }
    unsafe { state.cast::<T>().write(value) };
    state
}
