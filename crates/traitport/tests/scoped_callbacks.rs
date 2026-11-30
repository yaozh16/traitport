//! Exercise registered closure storage, receiver mutation and destruction through real tables.
use traitport::{interface, U64Callback, U64Callbacks};
use std::cell::Cell;

#[interface(id = "tests.registered-feed", version = 1)]
trait Feed<'event> {
    fn submit(&mut self, values: &[u16]);
    fn connect(callback: U64Callback<'event>, start: &[u64; 1]) -> Self;
    fn total(&self) -> u64;
}
struct Listener<'a> {
    callback: U64Callback<'a>,
    total: u64,
}
impl<'a> Feed<'a> for Listener<'a> {
    fn connect(callback: U64Callback<'a>, start: &[u64; 1]) -> Self {
        Self {
            callback,
            total: start[0],
        }
    }
    fn submit(&mut self, values: &[u16]) {
        for &value in values {
            self.total += self.callback.call(value.into());
        }
    }
    fn total(&self) -> u64 {
        self.total
    }
}
impl Drop for Listener<'_> {
    fn drop(&mut self) {
        self.callback.call(0);
    }
}
struct Listeners;
impl FeedProvider for Listeners {
    type Object<'a> = Listener<'a>;
}
traitport::export!(FeedModule => Listeners);

#[test]
fn moved_inline_callbacks_retain_captures_until_provider_destruction() {
    let root = traitport_root_v1();
    let module = FeedModule::try_from(unsafe { root.module() }).unwrap();
    let sum = Cell::new(0);
    U64Callbacks::scope(|source| {
        let make = |start| {
            let counter = Cell::new(start);
            let sum = &sum;
            move |input| {
                counter.set(counter.get() + 1);
                sum.set(sum.get() + counter.get());
                input + counter.get()
            }
        };
        let mut listeners: Vec<_> = (0..8)
            .map(|i| {
                let callback = source.try_inline(make(i)).ok().unwrap();
                module.connect(callback, &[10])
            })
            .collect();
        listeners.reverse();
        listeners[0].bind_submit()(&[2, 3]);
        assert_eq!(listeners[0].total(), 32);
        assert_eq!(listeners[0].bind_total()(), 32);
        assert_eq!(sum.get(), 17);
        drop(listeners);
    });
    assert_eq!(sum.get(), 55);
}

#[test]
fn large_and_drop_captures_can_be_borrowed_for_the_registration() {
    let root = traitport_root_v1();
    let module = FeedModule::try_from(unsafe { root.module() }).unwrap();
    let values = Box::new([3_u64; 12]);
    let owned = move |i| values[i as usize % values.len()];
    U64Callbacks::scope(|source| {
        let original = source.try_inline(owned).err().unwrap();
        let mut listener = module.connect(source.borrow(&original), &[0]);
        listener.submit(&[7, 1]);
        assert_eq!(listener.total(), 6);
    });

    let large = [2u64; 15];
    let callback = move |i: u64| large[i as usize % large.len()];
    U64Callbacks::scope(|source| {
        let original = source.try_inline(callback).err().unwrap();
        assert_eq!(source.borrow(&original).call(u64::MAX), 2);
    });
}

#[test]
fn over_aligned_captures_keep_their_alignment_on_the_borrowed_path() {
    #[repr(align(64))]
    struct Aligned(u64);
    impl Aligned {
        fn value(&self) -> u64 {
            self.0
        }
    }
    let aligned = Aligned(9);
    let callback = move |x: u64| x ^ aligned.value();
    U64Callbacks::scope(|source| {
        let original = source.try_inline(callback).err().unwrap();
        assert_eq!(source.borrow(&original).call(4), 13);
    });
}

#[interface(id = "tests.registered-feed", version = 1)]
trait NumericFeed<'event> {
    fn submit(&mut self, values: &[u16]);
    fn connect(callback: traitport::U64PairCallback<'event>, start: &[u64; 1]) -> Self;
    fn total(&self) -> u64;
}

struct NumericListener<'a> {
    callback: traitport::U64PairCallback<'a>,
    total: u64,
}
impl<'a> NumericFeed<'a> for NumericListener<'a> {
    fn connect(callback: traitport::U64PairCallback<'a>, start: &[u64; 1]) -> Self {
        Self {
            callback,
            total: start[0],
        }
    }
    fn submit(&mut self, values: &[u16]) {
        for &value in values {
            self.total = self.total.wrapping_add(self.callback.call(value.into()));
        }
    }
    fn total(&self) -> u64 {
        self.total
    }
}
impl Drop for NumericListener<'_> {
    fn drop(&mut self) {
        self.callback.call(0);
    }
}
struct NumericListeners;
impl NumericFeedProvider for NumericListeners {
    type Object<'a> = NumericListener<'a>;
}

thread_local! {
    static NUMERIC_CALLS: Cell<usize> = const { Cell::new(0) };
}
struct Tariff;
impl traitport::U64PairHandler for Tariff {
    fn call(rate: u64, charge: u64, units: u64) -> u64 {
        NUMERIC_CALLS.set(NUMERIC_CALLS.get() + 1);
        rate.wrapping_mul(units).wrapping_add(charge)
    }
}

#[test]
fn numeric_handlers_preserve_both_parameters_and_remain_callable_during_drop() {
    let old = traitport_root_v1();
    let new = traitport::Root::new(const { &[NumericFeedModule::export::<NumericListeners>()] });
    // Both factories and their immutable directories live in this test binary.
    assert!(NumericFeedModule::try_from(unsafe { old.module() }).is_err());
    assert!(FeedModule::try_from(unsafe { new.module() }).is_err());
    let module = NumericFeedModule::try_from(unsafe { new.module() }).unwrap();
    traitport::U64PairCallbacks::scope::<Tariff, _>(|s| {
        let rates = [(0, u64::MAX), (u64::MAX, 0), (1 << 63, 7), (91, 38)];
        let mut observers: Vec<_> = rates
            .iter()
            .map(|&(a, b)| module.connect(s.bind(a, b), &[1]))
            .collect();
        observers.reverse();
        for ((a, b), object) in rates.into_iter().rev().zip(&mut observers) {
            object.bind_submit()(&[3, 7]);
            assert_eq!(
                object.total(),
                a.wrapping_mul(10)
                    .wrapping_add(b.wrapping_mul(2))
                    .wrapping_add(1)
            );
        }
        drop(observers);
        assert_eq!(NUMERIC_CALLS.replace(0), 12);
    });
}

#[test]
fn borrowed_callbacks_keep_the_original_closures_interior_state() {
    let root = traitport_root_v1();
    let module = FeedModule::try_from(unsafe { root.module() }).unwrap();
    let value = Cell::new(5_u64);
    let handler = move |input| {
        value.set(value.get() + input);
        value.get()
    };
    U64Callbacks::scope(|source| {
        let mut listener = module.connect(source.borrow(&handler), &[0]);
        listener.submit(&[3]);
        assert_eq!(listener.total(), 8);
        assert_eq!(handler(4), 12);
        listener.submit(&[2]);
        assert_eq!(listener.total(), 22);
    });
    assert_eq!(handler(1), 15);
}

#[test]
fn inline_callbacks_keep_small_and_empty_captures_after_moves() {
    U64Callbacks::scope(|source| {
        let callback = source.try_inline(|value| value + 7).ok().unwrap();
        let moved = Box::new(callback);
        assert_eq!(moved.call(5), 12);
    });
    let count = Cell::new(1_u8);
    let handler = move |value| {
        count.set(count.get() + 1);
        value + u64::from(count.get())
    };
    U64Callbacks::scope(|source| {
        let callback = source.try_inline(handler).ok().unwrap();
        assert_eq!(callback.call(10), 12);
        let moved = Box::new(callback);
        assert_eq!(moved.call(10), 13);
    });
}
