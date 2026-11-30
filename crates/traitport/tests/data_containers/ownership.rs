//! Check that moves, partial initialization and unwinding release each owned element once.
use traitport::data::Vec;
use std::{
    cell::{Cell, RefCell},
    mem::size_of,
    panic::{catch_unwind, AssertUnwindSafe},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};

#[derive(Default)]
struct DropLog {
    dropped: RefCell<std::vec::Vec<usize>>,
    panic_on: Cell<Option<usize>>,
}

struct Tracked {
    id: usize,
    log: Rc<DropLog>,
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.log.dropped.borrow_mut().push(self.id);
        if self.log.panic_on.get() == Some(self.id) {
            self.log.panic_on.set(None);
            panic!("element drop failed");
        }
    }
}

impl DropLog {
    fn values(self: &Rc<Self>, count: usize) -> Vec<Tracked> {
        (0..count)
            .map(|id| Tracked {
                id,
                log: Rc::clone(self),
            })
            .collect()
    }

    fn assert_dropped(&self, expected: &[usize]) {
        let mut actual = self.dropped.borrow().clone();
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }
}

#[test]
fn moving_popping_and_partial_double_ended_iteration_drop_each_element_once() {
    let log = Rc::new(DropLog::default());
    let values = log.values(6);
    let mut moved = values;
    log.assert_dropped(&[]);
    let last = moved.pop().unwrap();
    assert_eq!(last.id, 5);
    drop(last);
    log.assert_dropped(&[5]);

    let mut iterator = moved.into_iter();
    assert_eq!(iterator.len(), 5);
    assert_eq!(iterator.size_hint(), (5, Some(5)));
    let first = iterator.next().unwrap();
    let back = iterator.next_back().unwrap();
    assert_eq!((first.id, back.id), (0, 4));
    assert_eq!(iterator.len(), 3);
    drop(iterator);
    log.assert_dropped(&[1, 2, 3, 5]);
    drop(first);
    drop(back);
    log.assert_dropped(&[0, 1, 2, 3, 4, 5]);

    let mut iterator = Vec::<u64>::new().into_iter();
    assert_eq!(iterator.next(), None);
    assert_eq!(iterator.next_back(), None);
    assert_eq!(iterator.len(), 0);
    let mut iterator = Vec::from([7]).into_iter();
    assert_eq!(iterator.next_back(), Some(7));
    assert_eq!(iterator.next(), None);
    assert_eq!(iterator.next_back(), None);
}

#[test]
fn zero_sized_elements_still_have_individual_ownership() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    #[repr(align(256))]
    struct ZeroSized;
    impl Drop for ZeroSized {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::SeqCst);
        }
    }

    assert_eq!(size_of::<ZeroSized>(), 0);
    let mut values = Vec::with_capacity(usize::MAX);
    for _ in 0..5 {
        values.push(ZeroSized);
    }
    assert_eq!(values.len(), 5);
    assert_eq!(values.capacity(), usize::MAX);
    assert_eq!(values.as_ptr() as usize % 256, 0);
    assert_eq!(DROPS.load(Ordering::SeqCst), 0);
    drop(values.pop());
    assert_eq!(DROPS.load(Ordering::SeqCst), 1);
    let mut iterator = values.into_iter();
    drop(iterator.next());
    drop(iterator.next_back());
    assert_eq!(DROPS.load(Ordering::SeqCst), 3);
    assert_eq!(iterator.len(), 2);
    drop(iterator);
    assert_eq!(DROPS.load(Ordering::SeqCst), 5);
    drop(Vec::<ZeroSized>::new());
    assert_eq!(DROPS.load(Ordering::SeqCst), 5);
}

#[test]
fn panicking_element_drop_still_cleans_the_remaining_vector_elements() {
    let log = Rc::new(DropLog::default());
    let values = log.values(5);
    log.panic_on.set(Some(1));
    assert!(catch_unwind(AssertUnwindSafe(|| drop(values))).is_err());
    log.assert_dropped(&[0, 1, 2, 3, 4]);
}

#[test]
fn panicking_truncation_preserves_the_remaining_prefix() {
    let log = Rc::new(DropLog::default());
    let mut values = log.values(5);
    log.panic_on.set(Some(2));
    assert!(catch_unwind(AssertUnwindSafe(|| values.truncate(2))).is_err());
    assert_eq!(values.len(), 2);
    assert_eq!((values[0].id, values[1].id), (0, 1));
    log.assert_dropped(&[2, 3, 4]);
    drop(values);
    log.assert_dropped(&[0, 1, 2, 3, 4]);
}

#[test]
fn panicking_iterator_drop_cleans_only_its_unconsumed_elements() {
    let log = Rc::new(DropLog::default());
    let mut iterator = log.values(5).into_iter();
    let first = iterator.next().unwrap();
    let last = iterator.next_back().unwrap();
    log.panic_on.set(Some(1));
    assert!(catch_unwind(AssertUnwindSafe(|| drop(iterator))).is_err());
    log.assert_dropped(&[1, 2, 3]);
    drop(first);
    drop(last);
    log.assert_dropped(&[0, 1, 2, 3, 4]);
}

#[derive(Default)]
struct CloneLog {
    attempts: Cell<usize>,
    cloned_drops: RefCell<std::vec::Vec<usize>>,
    original_drops: RefCell<std::vec::Vec<usize>>,
}

struct FallibleClone {
    id: usize,
    cloned: bool,
    log: Rc<CloneLog>,
}

impl Clone for FallibleClone {
    fn clone(&self) -> Self {
        let attempt = self.log.attempts.get();
        self.log.attempts.set(attempt + 1);
        if attempt == 2 {
            panic!("element clone failed");
        }
        Self {
            id: self.id,
            cloned: true,
            log: Rc::clone(&self.log),
        }
    }
}

impl Drop for FallibleClone {
    fn drop(&mut self) {
        let log = if self.cloned {
            &self.log.cloned_drops
        } else {
            &self.log.original_drops
        };
        log.borrow_mut().push(self.id);
    }
}

#[test]
fn panicking_clone_releases_its_initialized_prefix_without_touching_the_source() {
    let log = Rc::new(CloneLog::default());
    let values: Vec<_> = (0..4)
        .map(|id| FallibleClone {
            id,
            cloned: false,
            log: Rc::clone(&log),
        })
        .collect();
    assert!(catch_unwind(AssertUnwindSafe(|| values.clone())).is_err());
    assert_eq!(log.attempts.get(), 3);
    assert_eq!(*log.cloned_drops.borrow(), [0, 1]);
    assert!(log.original_drops.borrow().is_empty());
    assert_eq!(
        values
            .iter()
            .map(|value| value.id)
            .collect::<std::vec::Vec<_>>(),
        [0, 1, 2, 3]
    );
    drop(values);
    assert_eq!(*log.original_drops.borrow(), [0, 1, 2, 3]);
}

#[test]
fn panicking_slice_extension_keeps_existing_and_successfully_cloned_elements() {
    let log = Rc::new(CloneLog::default());
    let source: Vec<_> = (0..4)
        .map(|id| FallibleClone {
            id,
            cloned: false,
            log: Rc::clone(&log),
        })
        .collect();
    let mut destination = Vec::from([FallibleClone {
        id: 99,
        cloned: false,
        log: Rc::clone(&log),
    }]);
    assert!(catch_unwind(AssertUnwindSafe(|| destination.extend_from_slice(&source))).is_err());
    assert_eq!(destination.len(), 3);
    assert_eq!(
        destination
            .iter()
            .map(|value| value.id)
            .collect::<std::vec::Vec<_>>(),
        [99, 0, 1]
    );
    assert!(log.cloned_drops.borrow().is_empty());
    assert!(log.original_drops.borrow().is_empty());
    drop(destination);
    assert_eq!(*log.cloned_drops.borrow(), [0, 1]);
    assert_eq!(*log.original_drops.borrow(), [99]);
    drop(source);
    assert_eq!(*log.original_drops.borrow(), [99, 0, 1, 2, 3]);
}

#[test]
fn extending_with_inaccurate_size_hints_keeps_every_element_owned() {
    struct Hinted<I> {
        iterator: I,
        minimum: usize,
    }
    impl<I: Iterator> Iterator for Hinted<I> {
        type Item = I::Item;
        fn next(&mut self) -> Option<Self::Item> {
            self.iterator.next()
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            (self.minimum, None)
        }
    }
    for minimum in [0, 2, 17] {
        let log = Rc::new(DropLog::default());
        let mut values = Vec::new();
        values.extend(Hinted {
            iterator: (0..7).map(|id| Tracked {
                id,
                log: Rc::clone(&log),
            }),
            minimum,
        });
        assert_eq!(values.len(), 7);
        assert_eq!(
            values
                .iter()
                .map(|value| value.id)
                .collect::<std::vec::Vec<_>>(),
            [0, 1, 2, 3, 4, 5, 6]
        );
        log.assert_dropped(&[]);
        drop(values);
        log.assert_dropped(&[0, 1, 2, 3, 4, 5, 6]);
    }
}

#[test]
fn a_panicking_iterator_keeps_its_successfully_appended_prefix() {
    let log = Rc::new(DropLog::default());
    let mut values = log.values(2);
    assert!(
        catch_unwind(AssertUnwindSafe(|| values.extend((2..8).map(|id| {
            if id == 5 {
                panic!("element construction failed");
            }
            Tracked {
                id,
                log: Rc::clone(&log),
            }
        }))))
        .is_err()
    );
    assert_eq!(values.len(), 5);
    log.assert_dropped(&[]);
    drop(values);
    log.assert_dropped(&[0, 1, 2, 3, 4]);
}
