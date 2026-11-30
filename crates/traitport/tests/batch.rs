//! Ordered scalar calls, fallback, and ownership across independent provider exports.
use traitport::{__private::Export, Root};
use std::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
};

#[traitport::interface(batch, id = "tests.batches", version = 1)]
trait Ledger {
    fn open(offset: i64, init: &[i32]) -> Self;
    fn post(&mut self, change: i32, units: u16) -> i64;
    fn next(&self) -> i64;
    fn touch(&self);
    fn reset(&mut self, replacement: i64);
    fn active(&self, limit: i64) -> bool;
    fn observe(&self, id: &[u8; 2]) -> i64;
    fn copy(&mut self, out: &mut [i64]);
}
static DROPS: AtomicUsize = AtomicUsize::new(0);
struct Account {
    balance: i64,
    calls: Cell<i64>,
}
impl Ledger for Account {
    fn open(offset: i64, init: &[i32]) -> Self {
        Self {
            balance: offset + init.iter().copied().map(i64::from).sum::<i64>(),
            calls: Cell::default(),
        }
    }
    fn post(&mut self, change: i32, units: u16) -> i64 {
        self.touch();
        self.balance = self.balance * 2 + i64::from(change) * i64::from(units);
        self.balance
    }
    fn next(&self) -> i64 {
        self.touch();
        self.calls.get()
    }
    fn touch(&self) {
        self.calls.set(self.calls.get() + 1)
    }
    fn reset(&mut self, replacement: i64) {
        self.touch();
        self.balance = replacement
    }
    fn active(&self, limit: i64) -> bool {
        self.balance > limit
    }
    fn observe(&self, id: &[u8; 2]) -> i64 {
        self.calls.get() + i64::from(id[0])
    }
    fn copy(&mut self, out: &mut [i64]) {
        out.fill(self.balance)
    }
}
impl Drop for Account {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn batches_follow_scalar_order_and_check_lengths_before_writing() {
    static OLD: [Export; 1] = [LedgerModule::export::<Account>()];
    static NEW: [Export; 1] = [<LedgerModule as traitport::__private::BatchExport<Account>>::EXPORT];
    let initial = DROPS.load(Ordering::Relaxed);
    for root in [Root::new(&OLD), Root::new(&NEW)] {
        let module = LedgerBatchModule::try_from(unsafe { root.module() }).unwrap();
        let mut moved = Vec::new();
        for n in 0..32 {
            moved.push(module.open(n, &[1, 2]));
        }
        let mut object = moved.swap_remove(0);
        drop(moved);
        let mut result = [-1; 3];
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            object.post(&[2, 3, 4], &[1, 2], &mut result)
        }));
        assert!(failed.is_err());
        assert_eq!(result, [-1; 3]);
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            object.post(&[2, 3], &[1, 2], &mut result)
        }));
        assert!(failed.is_err());
        assert_eq!(result, [-1; 3]);
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            object.post(&[], &[1], &mut [])
        }));
        assert!(failed.is_err());
        object.touch(0);
        object.next(&mut []);
        object.reset(&[]);
        object.post(&[], &[], &mut []);
        assert_eq!(object.observe(&[0, 0]), 0);
        object.post(&[2, 3, 4], &[1, 2, 3], &mut result);
        assert_eq!(result, [8, 22, 56]);
        let mut flags = [false; 3];
        object.active(&[55, 56, 57], &mut flags);
        assert_eq!(flags, [true, false, false]);
        object.touch(4);
        object.next(&mut result);
        assert_eq!(result, [8, 9, 10]);
        object.reset(&[-3, 17]);
        object.copy(&mut result);
        assert_eq!(result, [17; 3]);
        assert_eq!(object.observe(&[1, 0]), 13);
    }
    assert_eq!(DROPS.load(Ordering::Relaxed) - initial, 64);
}

#[traitport::interface(batch, id = "tests.batches.native-origin", version = 1)]
trait Rate {
    fn create(rate: u64) -> Self;
    fn apply(&self, r#type: u64) -> u64;
}
struct Add(Cell<u64>);
struct Scale([u64; 7]);
impl Rate for Add {
    fn create(rate: u64) -> Self {
        Self(Cell::new(rate))
    }
    fn apply(&self, amount: u64) -> u64 {
        let rate = self.0.get();
        self.0.set(rate + 1);
        amount + rate
    }
}
impl Rate for Scale {
    fn create(rate: u64) -> Self {
        Self([rate; 7])
    }
    fn apply(&self, amount: u64) -> u64 {
        self.0[(amount % 7) as usize] * amount
    }
}
#[test]
fn batch_factory_and_entries_come_from_one_export() {
    // A single root can legitimately advertise different implementations of its two forms.
    static EXPORTS: [Export; 2] = [
        RateModule::export::<Scale>(),
        <RateModule as traitport::__private::BatchExport<Add>>::EXPORT,
    ];
    let root = Root::new(&EXPORTS);
    let module = unsafe { root.module() };
    assert_eq!(RateModule::bind(module).unwrap().create(5).apply(3), 15);
    let mut rows: Vec<_> = (0..100)
        .map(|s| RateBatchModule::try_from(module).unwrap().create(s))
        .collect();
    let moved = rows.swap_remove(5);
    let mut out = [0; 3];
    moved.apply(&[3, 3, 3], &mut out);
    assert_eq!(out, [8, 9, 10]);
    assert!(LedgerBatchModule::try_from(module).is_err());
}

mod names {
    // Ordinary interfaces keep their existing namespace, including application-owned batch types.
    #[traitport::interface(id = "tests.plain-names", version = 1)]
    trait Plain {
        fn export_batch() -> Self;
        fn value(&self) -> u64;
    }
    struct PlainBatchModule;
    impl Plain for PlainBatchModule {
        fn export_batch() -> Self {
            Self
        }
        fn value(&self) -> u64 {
            9
        }
    }

    #[repr(align(128))]
    struct Marker;
    static RELEASED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    impl Drop for Marker {
        fn drop(&mut self) {
            RELEASED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }

    #[traitport::interface(batch, id = "tests.batch-names", version = 1)]
    trait Entry {
        fn export_batch() -> Self;
        fn value(&self) -> usize;
    }
    impl Entry for Marker {
        fn export_batch() -> Self {
            Self
        }
        fn value(&self) -> usize {
            (self as *const Self).addr()
        }
    }
    traitport::export!(batch; EntryModule=>Marker);

    #[test]
    fn ordinary_factory_names_and_aligned_zero_sized_states_are_supported() {
        static ORDINARY: [traitport::__private::Export; 1] =
            [PlainModule::export::<PlainBatchModule>()];
        let plain = traitport::Root::new(&ORDINARY);
        let plain = PlainModule::bind(unsafe { plain.module() }).unwrap();
        assert_eq!(plain.export_batch().value(), 9);
        let root = traitport_root_v1();
        let before = RELEASED.load(std::sync::atomic::Ordering::Relaxed);
        let module = EntryBatchModule::try_from(unsafe { root.module() }).unwrap();
        let object = module.export_batch();
        let mut addresses = [0; 3];
        object.value(&mut addresses);
        assert_ne!(addresses[0], 0);
        assert!(addresses.iter().all(|v| *v == addresses[0] && v % 128 == 0));
        drop(object);
        assert_eq!(
            RELEASED.load(std::sync::atomic::Ordering::Relaxed) - before,
            1
        );
    }

    #[traitport::interface(batch, id = "tests.batch-try-from", version = 1)]
    trait Custom {
        fn try_from(value: u64) -> Self;
        fn value(&self) -> u64;
    }
    struct Number(u64);
    impl Custom for Number {
        fn try_from(value: u64) -> Self {
            Self(value)
        }
        fn value(&self) -> u64 {
            self.0
        }
    }
    #[test]
    fn factories_can_use_the_conversion_trait_method_name() {
        static ITEMS: [traitport::__private::Export; 1] =
            [<CustomModule as traitport::__private::BatchExport<Number>>::EXPORT];
        let root = traitport::Root::new(&ITEMS);
        let module = <CustomBatchModule as TryFrom<_>>::try_from(unsafe { root.module() }).unwrap();
        let mut out = [0];
        module.try_from(17).value(&mut out);
        assert_eq!(out, [17]);
    }
}

mod shared_columns {
    use super::*;

    #[traitport::interface(batch, id = "tests.overlapping-inputs", version = 1)]
    trait Total {
        fn open() -> Self;
        fn add(&self, left: u64, right: u64) -> u64;
    }
    struct Running(Cell<u64>);
    impl Total for Running {
        fn open() -> Self {
            Self(Cell::new(0))
        }
        fn add(&self, left: u64, right: u64) -> u64 {
            let next = self.0.get() + left + right;
            self.0.set(next);
            next
        }
    }
    #[test]
    fn shared_input_columns_may_overlap_while_the_receiver_updates_a_cell() {
        static EXPORTS: [Export; 1] =
            [<TotalModule as traitport::__private::BatchExport<Running>>::EXPORT];
        let root = Root::new(&EXPORTS);
        let total = TotalBatchModule::try_from(unsafe { root.module() })
            .unwrap()
            .open();
        let input = [1, 2, 3, 4];
        let mut output = [0; 3];
        total.add(&input[..3], &input[1..], &mut output);
        assert_eq!(output, [3, 8, 15]);
    }
}
