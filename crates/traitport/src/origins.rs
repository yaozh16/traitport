//! Bind a collection's origin tags to an ordered list of caller-visible modules.
use crate::DispatchIndex;
use alloc::{borrow::Cow, vec::Vec};

mod indexed;
mod rows;
pub use rows::TaggedRows;

mod sealed {
    pub trait List<M> {
        type Mapped<V>: List<V>;
        fn origin_count(&self) -> usize;
        fn map<V>(self, project: &impl Fn(M) -> V) -> Self::Mapped<V>;
        fn position(&self, matches: &impl Fn(&M) -> bool) -> Option<usize>;
        fn visit<R>(&self, index: usize, call: impl FnOnce(&M) -> R) -> Option<R>;
        /// Contiguous projections can adopt the registry's slot order at binding.
        fn slots_mut(&mut self) -> Option<&mut [M]> {
            None
        }
    }

    impl<M> List<M> for () {
        type Mapped<V> = ();
        fn origin_count(&self) -> usize {
            0
        }
        fn map<V>(self, _: &impl Fn(M) -> V) -> Self::Mapped<V> {}

        fn position(&self, _: &impl Fn(&M) -> bool) -> Option<usize> {
            None
        }
        fn visit<R>(&self, _: usize, _: impl FnOnce(&M) -> R) -> Option<R> {
            None
        }
    }

    impl<M, Rest: List<M>> List<M> for (M, Rest) {
        type Mapped<V> = (V, Rest::Mapped<V>);
        fn origin_count(&self) -> usize {
            1 + self.1.origin_count()
        }
        #[inline]
        fn map<V>(self, project: &impl Fn(M) -> V) -> Self::Mapped<V> {
            (project(self.0), self.1.map(project))
        }

        fn position(&self, matches: &impl Fn(&M) -> bool) -> Option<usize> {
            if matches(&self.0) {
                Some(0)
            } else {
                self.1.position(matches).map(|index| index + 1)
            }
        }

        #[inline(always)]
        fn visit<R>(&self, index: usize, call: impl FnOnce(&M) -> R) -> Option<R> {
            if index == 0 {
                Some(call(&self.0))
            } else {
                self.1.visit(index - 1, call)
            }
        }
    }
}

/// An immutable ordered list of modules for tagged dispatch.
/// Pass an array, vector or slice of modules for indexed lookup, or name the
/// individual roles with [`origins!`](crate::origins!) for separately bound provider roles.
pub trait Origins<M>: sealed::List<M> {}
impl<M, L: sealed::List<M>> Origins<M> for L {}

/// Name each provider role at the call site to bind its methods to the selected library.
#[macro_export]
macro_rules! origins {
    () => { () };
    ($first:expr $(, $rest:expr)* $(,)?) => { ($first, $crate::origins!($($rest),*)) };
}

#[doc(hidden)]
#[inline]
pub fn map_origins<M, V>(origins: impl Origins<M>, project: impl Fn(M) -> V) -> impl Origins<V> {
    origins.map(&project)
}

#[doc(hidden)]
#[inline(always)]
pub fn visit_origin<M, R>(
    origins: &impl Origins<M>,
    index: usize,
    call: impl FnOnce(&M) -> R,
) -> R {
    origins.visit(index, call).expect("tag verified at binding")
}

#[doc(hidden)]
pub fn bind_tags<'a, M, T, I: DispatchIndex>(
    indices: &'a [I],
    tables: &[T],
    origins: &impl Origins<M>,
    matches: impl Fn(&M, &T) -> bool,
) -> Option<Cow<'a, [I]>> {
    let order = origin_order(tables, origins, matches)?;
    Some(translate_tags(indices, &order))
}

/// Return one roster position per registered table. An empty map denotes identity.
fn origin_order<M, T, I: DispatchIndex>(
    tables: &[T],
    origins: &impl Origins<M>,
    matches: impl Fn(&M, &T) -> bool,
) -> Option<Vec<I>> {
    if tables
        .iter()
        .enumerate()
        .all(|(i, table)| origins.visit(i, |module| matches(module, table)) == Some(true))
    {
        return Some(Vec::new());
    }
    tables
        .iter()
        .map(|table| I::encode(origins.position(&|module| matches(module, table))?))
        .collect()
}

fn translate_tags<'a, I: DispatchIndex>(indices: &'a [I], order: &[I]) -> Cow<'a, [I]> {
    if order.is_empty() {
        Cow::Borrowed(indices)
    } else {
        Cow::Owned(indices.iter().map(|tag| order[tag.decode()]).collect())
    }
}
