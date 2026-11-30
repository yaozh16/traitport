//! Keep each state, table and reversible row tag together from insertion through binding.
use super::{indexed::bind_indices, map_origins, origin_order, sealed::List, Origins};
use crate::DispatchIndex;
use alloc::{boxed::Box, vec::Vec};
use core::{num::NonZeroUsize, ptr};

pub struct TaggedRows<'lib, S, T, I> {
    states: Vec<S>,
    indices: Vec<I>,
    tables: Vec<&'lib T>,
}

impl<'lib, S, T, I: DispatchIndex> TaggedRows<'lib, S, T, I> {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            states: Vec::with_capacity(capacity),
            indices: Vec::with_capacity(capacity),
            tables: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.states.len()
    }

    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    /// Consume the owner only after a representable tag and all storage are available.
    pub fn try_push<O>(
        &mut self,
        table: &'lib T,
        owner: O,
        into_state: impl FnOnce(O) -> S,
    ) -> Result<usize, O> {
        let position = self.tables.iter().position(|&t| ptr::eq(t, table));
        let Some(tag) = I::encode(position.unwrap_or(self.tables.len())) else {
            return Err(owner);
        };
        self.states.reserve(1);
        self.indices.reserve(1);
        if position.is_none() {
            self.tables.reserve(1);
        }
        let index = self.states.len();
        let state = into_state(owner);
        // From here every push fits. Append the registered table before publishing its tag.
        if position.is_none() {
            self.tables.push(table);
        }
        self.states.push(state);
        self.indices.push(tag);
        Ok(index)
    }

    #[inline]
    pub fn get(&self, index: usize) -> (&S, &'lib T) {
        let (state, origin) = Self::row(&self.states, &self.indices, index);
        (state, self.tables[origin])
    }

    #[inline]
    fn row<'a>(states: &'a [S], tags: &[I], index: usize) -> (&'a S, usize) {
        // Slicing to the common length gives both safe lookups one row bound.
        let len = states.len().min(tags.len());
        (&states[..len][index], tags[..len][index].decode())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&S, &'lib T)> {
        self.states
            .iter()
            .zip(self.indices.iter().map(|tag| self.tables[tag.decode()]))
    }

    /// Project a method once per registered table, in the same order as the row indices.
    #[inline]
    pub fn bind_method<'a, F: Copy + 'a>(
        &'a self,
        project: impl Fn(&T) -> F,
    ) -> impl Fn(usize) -> (&'a S, F) + 'a {
        let methods: Box<[_]> = self.tables.iter().map(|table| project(table)).collect();
        let states = self.states.as_slice();
        let indices = self.indices.as_slice();
        move |index| {
            let (state, origin) = Self::row(states, indices, index);
            (state, methods[origin])
        }
    }

    /// Check the exact origin of every row against a nonempty repeating sequence.
    #[inline]
    pub fn bind_cycle<'a, M: 'a, V: Copy + 'a>(
        &'a self,
        origins: impl Origins<M> + 'a,
        table: impl Fn(&M) -> &'lib T,
        method: impl Fn(M) -> V + 'a,
    ) -> Option<impl Fn(usize) -> (&'a S, V) + 'a> {
        let period = NonZeroUsize::new(origins.origin_count())?;
        for chunk in self.indices.chunks(period.get()) {
            for (slot, tag) in chunk.iter().enumerate() {
                let actual = self.tables[tag.decode()];
                if origins.visit(slot, |m| ptr::eq(table(m), actual)) != Some(true) {
                    return None;
                }
            }
        }
        let methods = map_origins(origins, method);
        let states = self.states.as_slice();
        Some(move |index| {
            let state = &states[index];
            let method = methods
                .visit(index % period, |m| *m)
                .expect("verified cycle slot");
            (state, method)
        })
    }

    /// Match all registered tables to the roster. The returned function borrows the rows.
    #[inline]
    pub fn bind<'a, M: 'a, V: Copy + 'a>(
        &'a self,
        origins: impl Origins<M> + 'a,
        table: impl Fn(&M) -> &'lib T,
        method: impl Fn(M) -> V + 'a,
    ) -> Option<impl Fn(usize) -> (&'a S, V) + 'a> {
        let order = origin_order(&self.tables, &origins, |m, t| ptr::eq(table(m), *t))?;
        let mut methods = map_origins(origins, method);
        let tags = bind_indices(&self.indices, &order, &mut methods);
        let states = self.states.as_slice();
        Some(move |index: usize| {
            let (state, role) = Self::row(states, &tags, index);
            // SAFETY: try_push issued every tag against a registered table. Binding
            // matched its roster slot, copied its method into the registry slot, or
            // translated the tag to that verified roster slot.
            let method = unsafe { methods.visit(role, |m| *m).unwrap_unchecked() };
            (state, method)
        })
    }
}
