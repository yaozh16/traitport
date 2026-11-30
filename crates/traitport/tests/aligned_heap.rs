//! A provider can align a heap allocation while keeping its ordinary and heap contracts.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[traitport::interface(id = "tests.aligned-heap", version = 1)]
trait Item {
    fn create(value: usize) -> Self;
    fn address(&self) -> usize;
    fn value(&self) -> usize;
}

struct Storage(usize);
static DROPS: AtomicUsize = AtomicUsize::new(0);

impl Item for Storage {
    fn create(value: usize) -> Self {
        Self(value)
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
    fn value(&self) -> usize {
        self.0
    }
}

impl Drop for Storage {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Relaxed);
    }
}

#[traitport::interface(id = "tests.aligned-heap-marker", version = 1)]
trait Marker {
    fn create() -> Self;
    fn address(&self) -> usize;
}

#[repr(align(256))]
struct Tag;
impl Marker for Tag {
    fn create() -> Self {
        Self
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}

traitport::export!(aligned_heap(64); ItemModule => Storage, MarkerModule => Tag);

#[test]
fn heap_alignment_preserves_state_and_destruction() {
    let root = traitport_root_v1();
    let module = unsafe { root.module() };
    let heap = ItemHeapModule::try_from(module).unwrap();
    let ordinary = ItemModule::bind(module).unwrap();
    let objects: Vec<_> = (0..16).map(|value| heap.create(value)).collect();
    for (i, object) in objects.iter().enumerate() {
        assert_eq!(object.address() % 64, 0);
        assert_eq!(object.value(), i);
    }
    assert_eq!(ordinary.create(23).value(), 23);
    drop(objects);
    assert_eq!(DROPS.load(Relaxed), 17);

    let marker = MarkerHeapModule::try_from(module).unwrap().create();
    assert_eq!(marker.address() % 256, 0);
}
