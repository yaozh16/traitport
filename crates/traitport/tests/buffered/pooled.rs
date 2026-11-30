//! Preserve each origin, state alignment and destruction order as rows and storage blocks grow.
use std::cell::{Cell, RefCell};

#[traitport::interface(id = "test.pooled-objects", version = 1)]
trait Item {
    fn open(id: u64, bytes: &[u8]) -> Self;
    fn tick(&self) -> u64;
    fn update(&mut self, bytes: &mut [u8]);
    fn address(&self) -> usize;
}

thread_local! { static RELEASED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) }; }

struct Small(u64);
#[repr(align(128))]
struct Large {
    id: u64,
    bytes: Vec<u8>,
    calls: Cell<u64>,
}
#[repr(align(256))]
struct Empty;
struct Huge([u8; 65537]);
impl Item for Small {
    fn open(id: u64, _: &[u8]) -> Self {
        Self(id)
    }
    fn tick(&self) -> u64 {
        self.0
    }
    fn update(&mut self, bytes: &mut [u8]) {
        bytes[0] += 1;
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
impl Item for Large {
    fn open(id: u64, bytes: &[u8]) -> Self {
        Self {
            id,
            bytes: bytes.to_vec(),
            calls: Cell::new(0),
        }
    }
    fn tick(&self) -> u64 {
        self.calls.set(self.calls.get() + 1);
        self.id + self.calls.get() + u64::from(self.bytes[0])
    }
    fn update(&mut self, bytes: &mut [u8]) {
        std::mem::swap(&mut self.bytes[0], &mut bytes[0]);
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
impl Item for Empty {
    fn open(_: u64, _: &[u8]) -> Self {
        Self
    }
    fn tick(&self) -> u64 {
        0
    }
    fn update(&mut self, _: &mut [u8]) {}
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
impl Item for Huge {
    fn open(id: u64, _: &[u8]) -> Self {
        Self([id as u8; 65537])
    }
    fn tick(&self) -> u64 {
        u64::from(self.0[self.0.len() - 1])
    }
    fn update(&mut self, bytes: &mut [u8]) {
        self.0[65536] = bytes[0];
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
}
impl Drop for Small {
    fn drop(&mut self) {
        RELEASED.with_borrow_mut(|v| v.push(self.0))
    }
}
impl Drop for Large {
    fn drop(&mut self) {
        RELEASED.with_borrow_mut(|v| v.push(self.id))
    }
}
impl Drop for Empty {
    fn drop(&mut self) {
        RELEASED.with_borrow_mut(|v| v.push(u64::MAX))
    }
}
impl Drop for Huge {
    fn drop(&mut self) {
        RELEASED.with_borrow_mut(|v| v.push(u64::MAX - 1))
    }
}

#[test]
fn mixed_states_survive_growth_and_release_in_insertion_order() {
    macro_rules! root {
        ($ty:ty) => {{
            static TABLE: [traitport::__private::Export; 1] = [ItemModule::export_buffered::<$ty>()];
            traitport::Root::new(&TABLE)
        }};
    }
    let roots = [root!(Small), root!(Large), root!(Empty), root!(Huge)];
    let layouts = roots
        .each_ref()
        .map(|root| ItemBufferedLayout::try_from(unsafe { root.module() }).unwrap());
    let mut rows = ItemPooledCollection::default();
    let mut expected = Vec::new();
    let mut addresses = Vec::new();
    for i in 0..2048 {
        let origin = if i == 1003 { 3 } else { i % 3 };
        let index = rows.open(layouts[origin], i as u64, &[2]);
        assert_eq!(index, i);
        expected.push(match origin {
            0 | 1 => i as u64,
            2 => u64::MAX,
            _ => u64::MAX - 1,
        });
        addresses.push((origin, rows.address(i)));
    }
    for (i, (origin, address)) in addresses.into_iter().enumerate().rev() {
        let mut bytes = [7];
        rows.update(i, &mut bytes);
        let expected_value = match origin {
            0 => {
                assert_eq!(bytes, [8]);
                i as u64
            }
            1 => {
                assert_eq!(address % 128, 0);
                assert_eq!(bytes, [2]);
                assert_eq!(rows.tick(i), i as u64 + 8);
                i as u64 + 9
            }
            2 => {
                assert_eq!(address % 256, 0);
                0
            }
            _ => 7,
        };
        assert_eq!(rows.tick(i), expected_value);
        if origin != 0 {
            assert_eq!(rows.address(i), address);
        }
    }
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rows.tick(2048))).is_err());
    drop(rows);
    RELEASED.with_borrow_mut(|v| assert_eq!(std::mem::take(v), expected));
}
