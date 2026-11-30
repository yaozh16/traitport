//! Project an ordered module array or runtime list into a contiguous method table.
use super::{sealed::List, translate_tags};
use crate::DispatchIndex;
use alloc::{borrow::Cow, vec::Vec};

pub(super) fn bind_indices<'a, I: DispatchIndex, V: Copy>(
    indices: &'a [I],
    order: &[I],
    methods: &mut impl List<V>,
) -> Cow<'a, [I]> {
    let Some(slots) = methods
        .slots_mut()
        .filter(|slots| slots.len() >= order.len())
    else {
        return translate_tags(indices, order);
    };
    if !order.is_empty() {
        // Gather before overwriting because a source can also be another entry's destination.
        let registered: Vec<_> = order.iter().map(|tag| slots[tag.decode()]).collect();
        slots[..order.len()].copy_from_slice(&registered);
    }
    Cow::Borrowed(indices)
}

impl<M, const N: usize> List<M> for [M; N] {
    type Mapped<V> = [V; N];

    fn origin_count(&self) -> usize {
        N
    }

    #[inline]
    fn map<V>(self, project: &impl Fn(M) -> V) -> [V; N] {
        <[M; N]>::map(self, project)
    }

    fn position(&self, matches: &impl Fn(&M) -> bool) -> Option<usize> {
        self.iter().position(matches)
    }

    #[inline]
    fn visit<R>(&self, index: usize, call: impl FnOnce(&M) -> R) -> Option<R> {
        self.get(index).map(call)
    }

    fn slots_mut(&mut self) -> Option<&mut [M]> {
        Some(self)
    }
}

impl<M> List<M> for Vec<M> {
    type Mapped<V> = Vec<V>;

    fn origin_count(&self) -> usize {
        self.len()
    }

    #[inline]
    fn map<V>(self, project: &impl Fn(M) -> V) -> Vec<V> {
        self.into_iter().map(project).collect()
    }

    fn position(&self, matches: &impl Fn(&M) -> bool) -> Option<usize> {
        self.iter().position(matches)
    }

    #[inline]
    fn visit<R>(&self, index: usize, call: impl FnOnce(&M) -> R) -> Option<R> {
        self.get(index).map(call)
    }

    fn slots_mut(&mut self) -> Option<&mut [M]> {
        Some(self)
    }
}

impl<M: Copy> List<M> for &[M] {
    type Mapped<V> = Vec<V>;

    fn origin_count(&self) -> usize {
        self.len()
    }

    #[inline]
    fn map<V>(self, project: &impl Fn(M) -> V) -> Vec<V> {
        self.iter().copied().map(project).collect()
    }

    fn position(&self, matches: &impl Fn(&M) -> bool) -> Option<usize> {
        self.iter().position(matches)
    }

    #[inline]
    fn visit<R>(&self, index: usize, call: impl FnOnce(&M) -> R) -> Option<R> {
        self.get(index).map(call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reordered_indexed_methods_borrow_the_original_row_tags() {
        let tags = [1u8, 0, 2, 0, 1];
        let order = [2, 0, 3];
        let mut methods = [10, 20, 30, 40];
        let bound = bind_indices(&tags, &order, &mut methods);
        assert!(matches!(bound, Cow::Borrowed(view) if core::ptr::eq(view, &tags[..])));
        assert_eq!(methods, [30, 10, 40, 40]);

        let mut named = crate::origins![10, 20, 30, 40];
        let translated = bind_indices(&tags, &order, &mut named);
        assert!(matches!(translated, Cow::Owned(_)));
        assert_eq!(&*translated, &[0, 2, 3, 2, 0]);
    }

    #[test]
    fn repeated_positions_can_be_resolved_with_a_shorter_method_list() {
        let mut methods = [10];
        let translated = bind_indices(&[1u8, 0], &[0, 0], &mut methods);
        assert_eq!(&*translated, &[0, 0]);
    }
}
