//! Store ordinary states and their origin tables in separate columns for indexed methods.
use crate::storage::Storage;
use alloc::{boxed::Box, vec::Vec};

pub struct MixedRows<'lib, T> {
    states: Vec<Storage>,
    origins: Vec<&'lib T>,
}

impl<'lib, T> MixedRows<'lib, T> {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            states: Vec::with_capacity(capacity),
            origins: Vec::with_capacity(capacity),
        }
    }

    pub fn push<O>(&mut self, origin: &'lib T, owner: O, into_state: impl FnOnce(O) -> Storage) {
        // Keep the original owner live until both appends can complete.
        self.states.reserve(1);
        self.origins.reserve(1);
        let state = into_state(owner);
        self.origins.push(origin);
        self.states.push(state);
    }

    #[inline]
    pub fn origin(&self, row: usize) -> &'lib T {
        self.origins[row]
    }

    pub fn states(&self) -> &[Storage] {
        &self.states
    }

    pub fn states_mut(&mut self) -> &mut [Storage] {
        &mut self.states
    }

    pub fn methods<F>(&self, project: impl Fn(&T) -> F) -> Box<[F]> {
        self.origins.iter().map(|&table| project(table)).collect()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&mut Storage, &'lib T)> {
        self.states.iter_mut().zip(self.origins.iter().copied())
    }
}
