//! Check reuse and destruction through the public intrusive heap export.
use traitport::interface;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[interface(id = "tests.intrusive-record", version = 1)]
trait Record {
    fn create(tag: u8) -> Self;
    fn tag(&self) -> u8;
    fn address(&self) -> usize;
}

// Successive slots have different word alignment even on a word-aligned block.
struct Entry([u8; size_of::<usize>() + 1]);
static DROPS: AtomicUsize = AtomicUsize::new(0);

impl Record for Entry {
    fn create(tag: u8) -> Self {
        Self([tag; size_of::<usize>() + 1])
    }
    fn tag(&self) -> u8 {
        self.0[0]
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        if self.tag() == 250 {
            let root = traitport_root_v1();
            let module = unsafe { root.module() };
            let child = RecordHeapModule::try_from(module).unwrap().create(0);
            assert_ne!(child.address(), self.address());
        }
        DROPS.fetch_add(1, Relaxed);
    }
}

#[interface(id = "tests.intrusive-byte", version = 1)]
trait Byte {
    fn create(tag: u8) -> Self;
    fn tag(&self) -> u8;
}

impl Byte for u8 {
    fn create(tag: u8) -> Self {
        tag
    }
    fn tag(&self) -> u8 {
        *self
    }
}

traitport::export!(buffered, packed, pooled_heap(intrusive), transient;
    RecordModule => Entry, ByteModule => u8);

#[test]
fn unaligned_vacancies_are_reused_after_destruction() {
    let root = traitport_root_v1();
    let module = unsafe { root.module() };
    let records = RecordHeapModule::try_from(module).unwrap();
    let keep = records.create(23);
    let first = records.create(250);
    let second = records.create(41);
    let (a, b) = (first.address(), second.address());
    assert_ne!(a % size_of::<usize>(), b % size_of::<usize>());
    drop(first);
    drop(second);
    assert_eq!(DROPS.load(Relaxed), 3);

    let new_first = records.create(53);
    let new_second = records.create(71);
    assert_eq!((new_first.address(), new_second.address()), (b, a));
    assert_eq!(
        (keep.tag(), new_first.tag(), new_second.tag()),
        (23, 53, 71)
    );
    drop((new_second, new_first, keep));
    assert_eq!(DROPS.load(Relaxed), 6);
}

#[test]
fn single_byte_states_reuse_slots_with_high_indices() {
    let root = traitport_root_v1();
    let module = unsafe { root.module() };
    let bytes = ByteHeapModule::try_from(module).unwrap();
    let mut objects: Vec<_> = (0..=4096).map(|i| Some(bytes.create(i as u8))).collect();
    for object in objects.iter_mut().skip(1).step_by(2) {
        drop(object.take());
    }
    for (i, object) in objects.iter_mut().enumerate().rev() {
        if object.is_none() {
            *object = Some(bytes.create((i as u8) ^ 0x69));
        }
    }
    for (i, object) in objects.into_iter().enumerate() {
        let expected = if i % 2 == 0 {
            i as u8
        } else {
            (i as u8) ^ 0x69
        };
        assert_eq!(object.unwrap().tag(), expected);
    }
}
