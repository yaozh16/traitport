//! A foreign heap table can use a null receiver for a stateless object.
use traitport::ObjectStore;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[traitport::interface(id = "tests.stateless", version = 1)]
trait Stateless {
    fn create() -> Self;
    fn apply(&self, value: usize) -> usize;
}

#[repr(C)]
struct Table {
    destroy: unsafe extern "C" fn(*mut ()),
    create: unsafe extern "C" fn() -> *mut (),
    apply: unsafe extern "C" fn(*mut (), usize) -> usize,
}

static NULL_DROPS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "C" fn create() -> *mut () {
    std::ptr::null_mut()
}
unsafe extern "C" fn apply(receiver: *mut (), value: usize) -> usize {
    if receiver.is_null() {
        value
    } else {
        0
    }
}
unsafe extern "C" fn destroy(receiver: *mut ()) {
    if receiver.is_null() {
        NULL_DROPS.fetch_add(1, Relaxed);
    }
}

static TABLE: Table = Table {
    destroy,
    create,
    apply,
};
static EXPORTS: [traitport::__private::Export; 1] = [unsafe {
    traitport::__private::Export::new(
        "tests.stateless@1|new:create()>|&:apply(usize)>usize|traitport.heap@1",
        (&TABLE as *const Table).cast(),
    )
}];

#[test]
fn preserves_a_null_receiver_through_binding_transfer_and_drop() {
    let root = traitport::Root::new(&EXPORTS);
    let module = StatelessHeapModule::try_from(unsafe { root.module() }).unwrap();
    let mut slot = Some(module.create());
    assert_eq!(slot.as_ref().unwrap().apply(19), 19);
    let owner = slot.take().unwrap();
    assert_eq!(module.bind_apply(&owner).unwrap()(23), 23);

    let mut rows = StatelessHeapCollection::<u8>::with_capacity(1);
    assert_eq!(rows.try_push(owner).ok(), Some(0));
    assert_eq!(rows.apply(0, 31), 31);
    assert_eq!(NULL_DROPS.load(Relaxed), 0);
    drop(rows);
    drop(module.create());
    assert_eq!(NULL_DROPS.load(Relaxed), 2);
}
