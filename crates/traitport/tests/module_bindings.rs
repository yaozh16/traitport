//! Checked module method binding must preserve origin, borrows and private storage.
use std::{
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering},
};

#[traitport::interface(id = "test.module-bind", version = 1)]
trait Counter {
    fn create(seed: u64) -> Self;
    fn add(&mut self, values: &[u64]);
    fn sum(&self, values: &[u64]) -> u64;
    fn array(&self, values: &[u64; 3]) -> u64;
}
struct Small(u64);
#[repr(align(64))]
struct Large([u64; 17]);
static DROPS: AtomicUsize = AtomicUsize::new(0);
// Both tests instantiate Large and share its destruction observer.
static OBSERVER: std::sync::Mutex<()> = std::sync::Mutex::new(());
impl Counter for Small {
    fn create(seed: u64) -> Self {
        Self(seed)
    }
    fn add(&mut self, values: &[u64]) {
        self.0 += values.iter().sum::<u64>();
    }
    fn sum(&self, values: &[u64]) -> u64 {
        self.0 + values.iter().sum::<u64>()
    }
    fn array(&self, values: &[u64; 3]) -> u64 {
        self.sum(values)
    }
}
impl Counter for Large {
    fn create(seed: u64) -> Self {
        Self([seed; 17])
    }
    fn add(&mut self, values: &[u64]) {
        self.0[16] += values.iter().sum::<u64>();
    }
    fn sum(&self, values: &[u64]) -> u64 {
        self.0[16] ^ values.iter().sum::<u64>()
    }
    fn array(&self, values: &[u64; 3]) -> u64 {
        self.sum(values)
    }
}
impl Drop for Large {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn rejects_other_tables_before_borrowing_their_state() {
    let _observer = OBSERVER.lock().unwrap();
    static SMALL: [traitport::__private::Export; 1] = [CounterModule::export::<Small>()];
    static LARGE: [traitport::__private::Export; 1] = [CounterModule::export::<Large>()];
    let small_root = traitport::Root::new(&SMALL);
    let large_root = traitport::Root::new(&LARGE);
    // Both roots refer to permanently linked immutable tables and code.
    let small = CounterModule::bind(unsafe { small_root.module() }).unwrap();
    let large = CounterModule::bind(unsafe { large_root.module() }).unwrap();
    let mut a = black_box(small.create(10));
    let before = DROPS.load(Ordering::Relaxed);
    {
        let mut b = black_box(large.create(20));
        assert!(small.bind_sum(&b).is_none());
        assert!(small.bind_add(&mut b).is_none());
        assert!(large.bind_array(&a).is_none());
        {
            let mut add = small.bind_add(&mut a).unwrap();
            add(&[1, 2]);
            let values = vec![3, 4];
            add(&values);
        }
        let sum = small.bind_sum(&a).unwrap();
        assert_eq!(sum(&[]), 20);
        assert_eq!(sum(&[5]), 25);
        assert_eq!(small.bind_array(&a).unwrap()(&[1, 2, 3]), 26);
        large.bind_add(&mut b).unwrap()(&[3]);
        assert_eq!(large.bind_sum(&b).unwrap()(&[2]), 21);
    }
    assert_eq!(DROPS.load(Ordering::Relaxed), before + 1);
}

#[test]
fn heap_bindings_preserve_origin_and_mutable_borrows() {
    let _observer = OBSERVER.lock().unwrap();
    static SMALL: [traitport::__private::Export; 1] = [CounterModule::export_heap::<Small>()];
    static LARGE: [traitport::__private::Export; 1] = [CounterModule::export_heap::<Large>()];
    let small_root = traitport::Root::new(&SMALL);
    let large_root = traitport::Root::new(&LARGE);
    // These independent tables and their code are permanently linked.
    let small = CounterHeapModule::try_from(unsafe { small_root.module() }).unwrap();
    let large = CounterHeapModule::try_from(unsafe { large_root.module() }).unwrap();
    let mut a = black_box(small.create(10));
    let mut b = black_box(large.create(20));
    assert!(small.bind_sum(&b).is_none());
    assert!(small.bind_add(&mut b).is_none());
    assert!(large.bind_array(&a).is_none());
    {
        let mut add = small.bind_add(&mut a).unwrap();
        add(&[1, 2]);
        add(&vec![3, 4]);
    }
    {
        let sum = small.bind_sum(&a).unwrap();
        assert_eq!(sum(&[]), 20);
        assert_eq!(sum(&vec![5]), 25);
    }
    assert_eq!(small.bind_array(&a).unwrap()(&[1, 2, 3]), 26);
    large.bind_add(&mut b).unwrap()(&[3]);
    assert_eq!(large.bind_sum(&b).unwrap()(&[2]), 21);

    let targets = [a, small.create(30)];
    let sum = small.bind_sum_array(&targets).unwrap();
    assert_eq!(sum(1, &[2]), 32);
    assert_eq!(sum(0, &[6]), 26);
    assert!(large.bind_sum_array(&targets).is_none());

    let mixed = [small.create(10), b];
    assert!(small.bind_sum_array(&mixed).is_none());
}

#[traitport::interface(id = "test.module-bind-names", version = 1)]
trait NamedMethods {
    fn r#bind_read_array(seed: u64) -> Self;
    fn read(&self) -> u64;
    fn value(&self) -> u64;
    fn r#value_array(&self) -> u64;
}

impl NamedMethods for Small {
    fn bind_read_array(seed: u64) -> Self {
        Self(seed)
    }

    fn read(&self) -> u64 {
        self.0
    }

    fn value(&self) -> u64 {
        self.0
    }

    fn value_array(&self) -> u64 {
        self.0 + 1
    }
}

#[test]
fn array_bindings_preserve_existing_method_names() {
    static EXPORTS: [traitport::__private::Export; 1] = [NamedMethodsModule::export_heap::<Small>()];
    let root = traitport::Root::new(&EXPORTS);
    let module = NamedMethodsHeapModule::try_from(unsafe { root.module() }).unwrap();
    let object = module.bind_read_array(10);
    assert_eq!(module.bind_read(&object).unwrap()(), 10);
    assert_eq!(module.bind_value_array(&object).unwrap()(), 11);
}
