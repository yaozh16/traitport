//! Fixed-capacity storage with a common stride for opaque states from several providers.
use super::LayoutBuffer;
use crate::{origins::TaggedRows, DispatchIndex};
use alloc::vec::Vec;
use core::alloc::Layout;

struct Slots {
    storage: LayoutBuffer,
    capacity: usize,
    stride: usize,
    alignment: usize,
}

impl Slots {
    fn new(capacity: usize, layouts: impl Iterator<Item = Layout>) -> Self {
        let (size, alignment) = layouts.fold((0, 1), |(size, alignment), layout| {
            (size.max(layout.size()), alignment.max(layout.align()))
        });
        let slot = Layout::from_size_align(size, alignment).expect("state layout overflow");
        let stride = slot.pad_to_align().size();
        let bytes = stride
            .checked_mul(capacity)
            .expect("collection size overflow");
        Self {
            storage: LayoutBuffer::new(bytes, alignment),
            capacity,
            stride,
            alignment,
        }
    }

    fn next(&self, index: usize, layout: Layout) -> Option<*mut ()> {
        if index == self.capacity || layout.size() > self.stride || layout.align() > self.alignment
        {
            return None;
        }
        Some(self.address(index))
    }

    #[inline]
    fn address(&self, index: usize) -> *mut () {
        self.storage.as_ptr().wrapping_byte_add(index * self.stride)
    }
}

pub struct StridedRows<'lib, Table> {
    slots: Slots,
    tables: Vec<&'lib Table>,
}

impl<'lib, Table> StridedRows<'lib, Table> {
    pub fn new(capacity: usize, layouts: impl Iterator<Item = Layout>) -> Self {
        Self {
            slots: Slots::new(capacity, layouts),
            tables: Vec::with_capacity(capacity),
        }
    }

    pub fn try_push(
        &mut self,
        table: &'lib Table,
        layout: Layout,
        initialize: impl FnOnce(*mut ()),
    ) -> Option<usize> {
        let index = self.tables.len();
        // All table slots are reserved. Publish the row after the provider finishes construction.
        initialize(self.slots.next(index, layout)?);
        self.tables.push(table);
        Some(index)
    }

    #[inline]
    pub fn get(&self, index: usize) -> (&'lib Table, *mut ()) {
        (self.tables[index], self.slots.address(index))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'lib Table, *mut ())> + '_ {
        self.tables
            .iter()
            .enumerate()
            .map(|(index, &table)| (table, self.slots.address(index)))
    }
}

pub struct IndexedStridedRows<'lib, Table, Index> {
    slots: Slots,
    // State lives in the slots. Only the source index occupies per-row registry storage.
    origins: TaggedRows<'lib, (), Table, Index>,
}

impl<'lib, Table, Index: DispatchIndex> IndexedStridedRows<'lib, Table, Index> {
    pub fn new(capacity: usize, layouts: impl Iterator<Item = Layout>) -> Self {
        Self {
            slots: Slots::new(capacity, layouts),
            origins: TaggedRows::with_capacity(capacity),
        }
    }

    pub fn try_push(
        &mut self,
        table: &'lib Table,
        layout: Layout,
        initialize: impl FnOnce(*mut ()),
    ) -> Option<usize> {
        let address = self.slots.next(self.origins.len(), layout)?;
        // The registry reserves a representable source before invoking the constructor.
        self.origins
            .try_push(table, initialize, |init| init(address))
            .ok()
    }

    #[inline]
    pub fn get(&self, index: usize) -> (&'lib Table, *mut ()) {
        (self.origins.get(index).1, self.slots.address(index))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'lib Table, *mut ())> + '_ {
        self.origins
            .iter()
            .enumerate()
            .map(|(index, (_, table))| (table, self.slots.address(index)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unrepresentable_source_never_runs_its_factory() {
        let tables = [0u64; 257];
        let layout = Layout::new::<u32>();
        let mut rows = IndexedStridedRows::<_, u8>::new(257, [layout].into_iter());
        for (i, table) in tables[..256].iter().enumerate() {
            assert_eq!(rows.try_push(table, layout, |_| ()), Some(i));
        }
        assert_eq!(
            rows.try_push(&tables[256], layout, |_| panic!("unexpected factory")),
            None
        );
        assert_eq!(rows.try_push(&tables[91], layout, |_| ()), Some(256));
        assert!(core::ptr::eq(rows.get(256).0, &tables[91]));
        let mut wide = IndexedStridedRows::<_, u16>::new(257, [layout].into_iter());
        for (i, table) in tables.iter().enumerate() {
            assert_eq!(wide.try_push(table, layout, |_| ()), Some(i));
        }
        assert!(core::ptr::eq(wide.get(256).0, &tables[256]));
    }
}
