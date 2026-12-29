//! Bind independently declared interfaces in a real shared library.
use traitport::{interface, Library};
use std::path::Path;

const PLUGIN_IMAGE: &str = env!("CARGO_CDYLIB_FILE_TRAITPORT_TEST_PLUGIN_traitport_test_plugin");

// Rust trait and argument names may differ across the boundary.
#[interface(id = "test.counter", version = 7)]
trait Accumulator {
    fn create(initial: u64) -> Self;
    fn add(&mut self, step: u64);
    fn total(&self, inputs: &[u64]) -> u64;
    fn alignment(&self) -> usize;
}

#[interface(id = "test.meter", version = 1)]
trait Meter {
    fn create() -> Self;
    fn tick(&self) -> u64;
    fn drops(&self) -> u64;
}

#[interface(id = "test.counter", version = 7)]
trait WrongReceiver {
    fn create(initial: u64) -> Self;
    fn add(&self, step: u64);
    fn total(&self, inputs: &[u64]) -> u64;
    fn alignment(&self) -> usize;
}

#[interface(id = "test.counter", version = 7)]
trait WrongArgument {
    fn create(initial: u64) -> Self;
    fn add(&mut self, step: u64);
    fn total(&self, inputs: &[u32]) -> u64;
    fn alignment(&self) -> usize;
}

#[interface(id = "test.counter", version = 8)]
trait WrongVersion {
    fn create(initial: u64) -> Self;
    fn add(&mut self, step: u64);
    fn total(&self, inputs: &[u64]) -> u64;
    fn alignment(&self) -> usize;
}

#[interface(id = "test.seeded", version = 1)]
trait Seeded {
    fn prepare(seed: u64, inputs: &[u64]) -> Self;
    fn apply(&mut self, inputs: &[u64]) -> u64;
}

fn fixture() -> Library {
    unsafe { Library::open(PLUGIN_IMAGE) }.unwrap()
}

#[test]
fn calls_and_destruction_use_the_origin_implementation() {
    let library = fixture();
    let module = library.module();
    let meters = MeterModule::bind(module).unwrap();
    let meter = meters.create();
    let before = meter.drops();
    {
        let other = meters.create();
        let tick = other.bind_tick();
        assert_eq!((tick(), tick(), other.tick()), (1, 2, 3));
        let mut counter = AccumulatorModule::bind(module).unwrap().create(41);
        counter.bind_add()(1);
        assert_eq!(counter.alignment(), 0);
        let sum = counter.bind_total();
        assert_eq!(sum(&[]), 42);
        assert_eq!(sum(&[1, 2, 3]), 48);
    }
    assert_eq!(meter.drops() - before, 2);

    // Reallocation moves inline state and overflow pointers, never their owners.
    let before = meter.drops();
    {
        let mut counters = AccumulatorCollection::from(AccumulatorModule::bind(module).unwrap());
        let mut clocks = MeterCollection::from(meters);
        for i in 0..257 {
            assert_eq!(counters.create(i), i as usize);
            assert_eq!(clocks.create(), i as usize);
        }
        for i in 0..257 {
            counters.add(i, 10);
            assert_eq!(counters.total(i, &[1, 2]), i as u64 + 13);
            assert_eq!(counters.alignment(i), 0);
            assert_eq!(clocks.tick(i), 1);
            assert_eq!(clocks.tick(i), 2);
        }
    }
    assert_eq!(meter.drops() - before, 514);

    let before = meter.drops();
    let counters = AccumulatorTransient::try_from(module).unwrap();
    assert_eq!(counters.total((41,), (&[1, 2, 3],)), 47);
    assert_eq!(counters.alignment((1,), ()), 0);
    counters.add((1,), (2,));
    let clocks = MeterTransient::try_from(module).unwrap();
    assert_eq!(clocks.tick((), ()), 1);
    assert_eq!(clocks.tick((), ()), 1);
    let seeded = SeededTransient::try_from(module).unwrap();
    assert_eq!(seeded.apply((10, &[1, 2]), (&[3, 4],)), 20);
    assert_eq!(seeded.apply((10, &[]), (&[],)), 10);
    assert_eq!(meter.drops() - before, 7);

    let before = meter.drops();
    {
        let mut counter = AccumulatorHeapModule::try_from(module).unwrap().create(40);
        counter.bind_add()(2);
        assert_eq!(counter.alignment(), 0);
        assert_eq!(counter.bind_total()(&[1, 2]), 45);
        // Moving the owner keeps the concrete allocation in place.
        let moved = counter;
        assert_eq!(moved.total(&[]), 42);
        let clock = MeterHeapModule::try_from(module).unwrap().create();
        assert_eq!((clock.bind_tick()(), clock.tick()), (1, 2));
        let mut seeded = SeededHeapModule::try_from(module)
            .unwrap()
            .prepare(10, &[1, 2]);
        assert_eq!(seeded.bind_apply()(&[3, 4]), 20);
        assert_eq!(seeded.apply(&[]), 20);
    }
    assert_eq!(meter.drops() - before, 3);
}

#[test]
fn rejects_incompatible_contracts_before_constructing_objects() {
    let library = fixture();
    let module = library.module();
    assert!(WrongReceiverModule::bind(module).is_err());
    assert!(WrongArgumentModule::bind(module).is_err());
    assert!(WrongVersionModule::bind(module).is_err());
    assert!(WrongVersionTransient::try_from(module).is_err());
    assert!(WrongArgumentTransient::try_from(module).is_err());
    assert!(WrongReceiverTransient::try_from(module).is_err());
    assert!(WrongReceiverHeapModule::try_from(module).is_err());
    assert!(WrongArgumentHeapModule::try_from(module).is_err());
    assert!(WrongVersionHeapModule::try_from(module).is_err());
    assert!(WrongReceiverPackedModule::try_from(module).is_err());
    assert!(WrongArgumentPackedModule::try_from(module).is_err());
    assert!(WrongVersionPackedModule::try_from(module).is_err());
    assert!(WrongReceiverBufferedModule::<8>::try_from(module).is_err());
    assert!(WrongArgumentBufferedModule::<8>::try_from(module).is_err());
    assert!(WrongVersionBufferedModule::<8>::try_from(module).is_err());
    assert!(WrongVersionBufferedLayout::try_from(module).is_err());
}

#[test]
fn heap_module_bindings_keep_independently_loaded_origins_separate() {
    let source = Path::new(PLUGIN_IMAGE);
    let filename = source.file_name().unwrap().to_string_lossy();
    let directory = std::env::temp_dir().join(format!(
        "traitport-origins-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let first_path = directory.join(format!("first-{filename}"));
    let second_path = directory.join(format!("second-{filename}"));
    // Distinct files prevent the loader from coalescing repeated opens of one image.
    std::fs::copy(source, &first_path).unwrap();
    std::fs::copy(source, &second_path).unwrap();
    for _ in 0..3 {
        let first = unsafe { Library::open(&first_path) }.unwrap();
        let second = unsafe { Library::open(&second_path) }.unwrap();
        let a = AccumulatorHeapModule::try_from(first.module()).unwrap();
        let b = AccumulatorHeapModule::try_from(second.module()).unwrap();
        let first_meter = MeterModule::bind(first.module()).unwrap().create();
        let second_meter = MeterModule::bind(second.module()).unwrap().create();
        assert_eq!((first_meter.drops(), second_meter.drops()), (0, 0));
        let mut left = a.create(10);
        let mut right = b.create(20);
        assert!(a.bind_total(&right).is_none());
        assert!(b.bind_add(&mut left).is_none());
        assert_eq!(a.bind_alignment(&left).unwrap()(), 0);
        a.bind_add(&mut left).unwrap()(5);
        {
            let total = a.bind_total(&left).unwrap();
            assert_eq!(total(&[]), 15);
            assert_eq!(total(&vec![1, 2]), 18);
        }
        drop(left);
        assert_eq!((first_meter.drops(), second_meter.drops()), (1, 0));
        let packed_a = AccumulatorPackedModule::try_from(first.module()).unwrap();
        let packed_b = AccumulatorPackedModule::try_from(second.module()).unwrap();
        let mut packed = packed_a.collection(1);
        for i in 0..257 {
            assert_eq!(packed.create(i), i as usize);
            assert_eq!(packed.alignment(i as usize), 0);
        }
        assert!(packed_b.bind_total(&packed).is_none());
        assert!(packed_b.bind_add(&mut packed).is_none());
        packed_a.bind_add(&mut packed).unwrap()(0, 7);
        {
            let total = packed_a.bind_total(&packed).unwrap();
            assert_eq!(total(0, &[3]), 10);
            assert_eq!(total(256, &[]), 256);
        }
        drop(packed);
        assert_eq!((first_meter.drops(), second_meter.drops()), (258, 0));
        let buffered_a = AccumulatorBufferedModule::<8>::try_from(first.module()).unwrap();
        let buffered_b = AccumulatorBufferedModule::<8>::try_from(second.module()).unwrap();
        let mut buffered_left = buffered_a.create(30);
        let buffered_right = buffered_b.create(40);
        assert!(buffered_a.bind_total(&buffered_right).is_none());
        assert!(buffered_b.bind_add(&mut buffered_left).is_none());
        assert_eq!(buffered_left.alignment(), 0);
        buffered_left.bind_add()(1);
        assert_eq!(buffered_a.bind_total(&buffered_left).unwrap()(&[2]), 33);
        drop(buffered_left);
        let meter_module = MeterBufferedModule::<8>::try_from(first.module()).unwrap();
        let moved_meters = vec![meter_module.create()];
        assert_eq!(moved_meters[0].tick(), 1);
        assert_eq!(moved_meters[0].bind_tick()(), 2);
        drop(moved_meters);
        assert_eq!(first_meter.drops(), 260);
        let mut mixed = AccumulatorBufferedCollection::<8>::with_capacity(0);
        mixed.push(buffered_a.create(50));
        mixed.push(buffered_b.create(60));
        mixed.add(0, 3);
        mixed.add(1, 7);
        assert_eq!(mixed.total(0, &[2]), 55);
        assert_eq!(mixed.total(1, &[2]), 69);
        assert_eq!((mixed.alignment(0), mixed.alignment(1)), (0, 0));
        drop(mixed);
        assert_eq!((first_meter.drops(), second_meter.drops()), (261, 1));
        {
            let mut tagged = AccumulatorTaggedCollection::<8>::with_capacity(0);
            assert!(tagged.try_push(buffered_a.create(70)).is_ok());
            assert!(tagged.try_push(buffered_b.create(80)).is_ok());
            tagged.add(0, 3);
            tagged.add(1, 7);
            assert_eq!((tagged.total(0, &[2]), tagged.total(1, &[2])), (75, 89));
            assert!(
                AccumulatorTaggedDispatch::total(&tagged, traitport::origins![buffered_a]).is_none()
            );
            {
                let total = AccumulatorTaggedDispatch::total(
                    &tagged,
                    traitport::origins![buffered_b, buffered_a],
                )
                .unwrap();
                assert_eq!((total(1, &[3]), total(0, &[1, 2])), (90, 76));
            }
            let modules = [buffered_b, buffered_a];
            {
                let mut add =
                    AccumulatorTaggedDispatch::add(&mut tagged, modules.as_slice()).unwrap();
                add(0, 2);
                add(1, 4);
            }
            {
                let total = AccumulatorTaggedDispatch::total(&tagged, modules).unwrap();
                assert_eq!((total(0, &[]), total(1, &[])), (75, 91));
            }
            assert_eq!((tagged.alignment(0), tagged.alignment(1)), (0, 0));
            let mut clocks = MeterTaggedCollection::<8>::with_capacity(0);
            assert!(clocks
                .try_push(
                    MeterBufferedModule::<8>::try_from(first.module())
                        .unwrap()
                        .create()
                )
                .is_ok());
            assert!(clocks
                .try_push(
                    MeterBufferedModule::<8>::try_from(second.module())
                        .unwrap()
                        .create()
                )
                .is_ok());
            assert_eq!((clocks.tick(0), clocks.tick(1), clocks.tick(0)), (1, 1, 2));
        }
        assert_eq!((first_meter.drops(), second_meter.drops()), (263, 3));
        let tick = MeterBufferedMethod::tick(
            MeterBufferedModule::<1>::try_from(first.module())
                .unwrap()
                .create(),
        );
        let mut update = SeededBufferedMethod::apply(
            SeededBufferedModule::<1>::try_from(second.module())
                .unwrap()
                .prepare(10, &[2]),
        );
        assert_eq!((tick(), update(&[3]), tick()), (1, 15, 2));
        drop(tick);
        assert_eq!((first_meter.drops(), second_meter.drops()), (264, 3));
        drop(first_meter);
        drop(first);
        assert_eq!(update(&[1, 2]), 18);
        drop(update);
        assert_eq!(buffered_b.bind_total(&buffered_right).unwrap()(&[2]), 42);
        drop(buffered_right);
        // Closing one origin must leave the other origin's methods usable.
        b.bind_add(&mut right).unwrap()(2);
        assert_eq!(b.bind_total(&right).unwrap()(&[3]), 25);
        drop(right);
        assert_eq!(second_meter.drops(), 6);
        drop(second_meter);
        drop(second);
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[interface(id = "test.binary-scan", version = 1)]
trait BinaryScan {
    fn create() -> Self;
    fn scan(&self, rows: traitport::ByteVisitor<'_>) -> usize;
    fn columns(&self, names: traitport::TextVisitor<'_>);
}

#[interface(id = "test.binary-scan", version = 1)]
trait WrongVisitor {
    fn create() -> Self;
    fn scan(&self, rows: traitport::TextVisitor<'_>) -> usize;
    fn columns(&self, names: traitport::TextVisitor<'_>);
}

#[test]
fn binary_scan_honors_early_stop_and_rejects_text_visitors() {
    let library = fixture();
    assert!(WrongVisitorModule::bind(library.module()).is_err());
    let scan = BinaryScanModule::bind(library.module()).unwrap().create();
    let expected = [vec![], vec![0, 255], vec![42]];
    for limit in 1..=4 {
        let mut rows = Vec::new();
        let count = scan.scan(traitport::ByteVisitor::new(&mut |row| {
            rows.push(row.to_vec());
            rows.len() < limit
        }));
        assert_eq!(count, limit.min(3));
        assert_eq!(rows, expected[..count]);
    }
}

#[test]
fn borrowed_column_names_reach_the_host_in_order() {
    let library = fixture();
    let scan = BinaryScanModule::bind(library.module()).unwrap().create();
    let mut names = Vec::new();
    scan.columns(traitport::TextVisitor::new(&mut |name| {
        names.push(name.to_owned());
    }));
    assert_eq!(names, ["id", "名称", "payload"]);
}
