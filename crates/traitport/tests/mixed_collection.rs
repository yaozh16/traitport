//! Indexed calls and destruction on ordinary states from independent origins.
use std::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
};

#[traitport::interface(id = "test.mixed-rows", version = 1)]
trait Reading {
    fn create(value: u64) -> Self;
    fn tick(&self) -> u64;
    fn add(&mut self, increments: &[u64]) -> u64;
}

struct Plain(u64);
impl Reading for Plain {
    fn create(value: u64) -> Self {
        Self(value)
    }
    fn tick(&self) -> u64 {
        self.0
    }
    fn add(&mut self, increments: &[u64]) -> u64 {
        self.0 += increments.iter().sum::<u64>();
        self.0
    }
}

struct Small(Cell<u64>);
#[repr(align(128))]
struct Aligned(u64);
static SMALL_DROPS: AtomicUsize = AtomicUsize::new(0);
static ALIGNED_DROPS: AtomicUsize = AtomicUsize::new(0);

impl Reading for Small {
    fn create(value: u64) -> Self {
        Self(Cell::new(value))
    }
    fn tick(&self) -> u64 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
    fn add(&mut self, increments: &[u64]) -> u64 {
        *self.0.get_mut() += increments.iter().sum::<u64>();
        self.0.get()
    }
}
impl Reading for Aligned {
    fn create(value: u64) -> Self {
        Self(value)
    }
    fn tick(&self) -> u64 {
        self.0 + 1000
    }
    fn add(&mut self, increments: &[u64]) -> u64 {
        self.0 += 2 * increments.iter().sum::<u64>();
        self.0
    }
}
impl Drop for Small {
    fn drop(&mut self) {
        SMALL_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}
impl Drop for Aligned {
    fn drop(&mut self) {
        ALIGNED_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn bindings_use_the_origin_of_each_row_and_drop_it_once() {
    static SMALL: [traitport::__private::Export; 1] = [ReadingModule::export::<Small>()];
    static ALIGNED: [traitport::__private::Export; 1] = [ReadingModule::export::<Aligned>()];
    let small_root = traitport::Root::new(&SMALL);
    let aligned_root = traitport::Root::new(&ALIGNED);
    // The immutable tables and their code are permanently linked into this test.
    let small = ReadingModule::bind(unsafe { small_root.module() }).unwrap();
    let aligned = ReadingModule::bind(unsafe { aligned_root.module() }).unwrap();
    let irregular = |i: usize| i.count_ones() % 2 == 0;
    let mut rows: ReadingMixedCollection = std::iter::empty().collect();
    rows.extend((0..257).map(|i| {
        if irregular(i) {
            small.create(i as u64)
        } else {
            aligned.create(i as u64)
        }
    }));
    {
        let mut add = rows.bind_add();
        for i in 0..257 {
            add(i, &[2, 3]);
        }
    }
    for i in (0..257).rev() {
        let expected = i as u64 + if irregular(i) { 6 } else { 1010 };
        assert_eq!(rows.tick(i), expected);
    }
    {
        let tick = rows.bind_tick();
        for i in 0..257 {
            assert_eq!(tick(i), i as u64 + if irregular(i) { 7 } else { 1010 });
        }
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tick(257))).is_err());
    }
    drop(rows);
    let small_count = (0..257).filter(|&i| irregular(i)).count();
    assert_eq!(SMALL_DROPS.load(Ordering::Relaxed), small_count);
    assert_eq!(ALIGNED_DROPS.load(Ordering::Relaxed), 257 - small_count);

    {
        let tick = ReadingMixedMethod::tick([small.create(3), aligned.create(4)]);
        assert_eq!((tick(0), tick(1), tick(0)), (4, 1004, 5));
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tick(2))).is_err());
    }
    {
        let mut add = ReadingMixedMethod::add([aligned.create(4), small.create(3)]);
        assert_eq!((add(0, &[5]), add(1, &[7]), add(1, &[2])), (14, 10, 12));
    }
    // The destructor column can start after inline rows that need no cleanup.
    static PLAIN: [traitport::__private::Export; 1] = [ReadingModule::export::<Plain>()];
    let plain_root = traitport::Root::new(&PLAIN);
    let plain = ReadingModule::bind(unsafe { plain_root.module() }).unwrap();
    {
        let tick = ReadingMixedMethod::tick([
            plain.create(11),
            aligned.create(22),
            plain.create(33),
            small.create(44),
        ]);
        assert_eq!((tick(0), tick(1), tick(2), tick(3)), (11, 1022, 33, 45));
    }
    // An iterator may unwind after ownership of its first rows has transferred.
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let objects = (0..4).map(|i| match i {
            0 => plain.create(0),
            1 => small.create(0),
            2 => aligned.create(0),
            _ => panic!("stop building rows"),
        });
        drop(ReadingMixedMethod::tick(objects));
    }));
    assert!(failed.is_err());
    assert_eq!(SMALL_DROPS.load(Ordering::Relaxed), small_count + 4);
    assert_eq!(ALIGNED_DROPS.load(Ordering::Relaxed), 257 - small_count + 4);
}
