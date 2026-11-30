//! Mixed-origin rows with inline small states and shared blocks for larger states.
use super::{blocks::Blocks, Buffer};
use alloc::vec::Vec;
use core::{alloc::Layout, marker::PhantomData, mem::align_of};

struct Row<'lib, Table> {
    table: *const Table,
    state: Buffer<1>,
    origin: PhantomData<&'lib Table>,
}

impl<'lib, Table> Row<'lib, Table> {
    #[inline]
    fn parts(&self) -> (&'lib Table, *mut ()) {
        let slot = self.state.as_ptr();
        let external = self.table.addr() & 1 != 0;
        // External rows hold a pointer to an initialized state in a live block.
        let state = if external {
            unsafe { slot.cast::<*mut ()>().read() }
        } else {
            slot
        };
        // Removing the placement bit recovers the original borrowed table and provenance.
        (unsafe { &*self.table.map_addr(|addr| addr & !1) }, state)
    }
}

/// The generated owner destroys each state through its verified origin before dropping these rows.
pub struct PooledRows<'lib, Table> {
    rows: Vec<Row<'lib, Table>>,
    blocks: Blocks,
}

impl<'lib, Table> PooledRows<'lib, Table> {
    pub fn with_capacity(count: usize) -> Self {
        Self {
            rows: Vec::with_capacity(count),
            blocks: Blocks::default(),
        }
    }

    pub fn push(
        &mut self,
        table: &'lib Table,
        layout: Layout,
        initialize: impl FnOnce(*mut ()),
    ) -> usize {
        const { assert!(align_of::<Table>() >= 2) };
        self.rows.reserve(1);
        let mut table = core::ptr::from_ref(table);
        let state = Buffer::empty();
        let slot = state.as_ptr();
        let destination = if Buffer::<1>::fits(layout.size(), layout.align()) {
            slot
        } else {
            let pointer = self.blocks.allocate(layout);
            unsafe { slot.cast::<*mut ()>().write(pointer) };
            table = table.map_addr(|addr| addr | 1);
            pointer
        };
        initialize(destination);
        let index = self.rows.len();
        self.rows.push(Row {
            table,
            state,
            origin: PhantomData,
        });
        index
    }

    #[inline]
    pub fn get(&self, index: usize) -> (&'lib Table, *mut ()) {
        self.rows[index].parts()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'lib Table, *mut ())> + '_ {
        self.rows.iter().map(Row::parts)
    }
}
