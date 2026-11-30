//! A provider fold and an older ordinary provider consume the same ordered events.
use std::cell::Cell;

#[traitport::interface(batch, fold, id = "tests.event-fold", version = 1)]
trait Events {
    fn open(key: u64) -> Self;
    fn digest(&self, accumulator: u64, event: u8) -> u64;
    fn append(&mut self, accumulator: bool, event: i32) -> bool;
    fn total(&self) -> u32;
    fn widen(&self, left: u8, right: u8) -> u16;
    fn history(&self, output: &mut [i32]);
}

struct Log {
    key: u64,
    visits: Cell<u32>,
    events: Vec<i32>,
}
impl Events for Log {
    fn open(key: u64) -> Self {
        Self {
            key,
            visits: Cell::new(0),
            events: Vec::new(),
        }
    }
    fn digest(&self, accumulator: u64, event: u8) -> u64 {
        self.visits.set(self.visits.get() + 1);
        accumulator.rotate_left(3) ^ (self.key + u64::from(event) + u64::from(self.visits.get()))
    }
    fn append(&mut self, accumulator: bool, event: i32) -> bool {
        self.events.push(if accumulator { event } else { -event });
        event > 0 && !accumulator
    }
    fn total(&self) -> u32 {
        self.visits.get()
    }
    fn widen(&self, left: u8, right: u8) -> u16 {
        u16::from(left) + u16::from(right)
    }
    fn history(&self, output: &mut [i32]) {
        output.copy_from_slice(&self.events);
    }
}
traitport::export!(batch, fold; EventsModule => Log);

#[test]
fn provider_and_fallback_preserve_accumulators_and_each_call() {
    static OLD: [traitport::__private::Export; 1] = [EventsModule::export::<Log>()];
    for root in [traitport_root_v1(), traitport::Root::new(&OLD)] {
        let image = unsafe { root.module() };
        let module = EventsFoldModule::try_from(image).unwrap();
        let mut obj = module.open(13);
        let mut reference = EventsModule::bind(image).unwrap().open(13);
        let events = [9, 0, 11, 6, 130];
        assert_eq!(obj.digest(25, &[]), 25);
        assert_eq!(obj.total(), 0);
        let expected = events.iter().fold(25, |a, &e| reference.digest(a, e));
        let head = obj.digest(25, &events[..1]);
        assert_eq!(obj.digest(head, &events[1..]), expected);
        assert_eq!(obj.total(), events.len() as u32);
        let events = [2, -7, 9, 2, 15];
        let expected = events.iter().fold(true, |a, &e| reference.append(a, e));
        assert!(obj.append(true, &[]));
        assert_eq!(obj.append(true, &events), expected);
        let mut actual = [0; 5];
        let mut log = [0; 5];
        obj.history(&mut actual);
        reference.history(&mut log);
        assert_eq!(actual, log);
        assert_eq!(obj.widen(201, 120), 321);
        let batch = EventsBatchModule::try_from(image).unwrap().open(13);
        let mut out = [0; 2];
        batch.widen(&[255, 1], &[2, 0], &mut out);
        assert_eq!(out, [257, 1]);
    }
}

mod independent_directories {
    use traitport::__private::{BatchExport, Export, FoldExport};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[traitport::interface(batch, fold, id = "tests.event-origins", version = 1)]
    trait Source {
        fn open() -> Self;
        fn origin(&self) -> u64;
        fn add(&self, accumulator: u64, event: u16) -> u64;
    }
    static DROPS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
    struct Provider<const ID: usize>(u64);
    impl<const ID: usize> Source for Provider<ID> {
        fn open() -> Self {
            Self(ID as u64)
        }
        fn origin(&self) -> u64 {
            self.0
        }
        fn add(&self, accumulator: u64, event: u16) -> u64 {
            accumulator + u64::from(event) + self.0 + ID as u64
        }
    }
    impl<const ID: usize> Drop for Provider<ID> {
        fn drop(&mut self) {
            DROPS[ID].fetch_add(1, Ordering::Relaxed);
        }
    }
    static EXPORTS: [Export; 3] = [
        SourceModule::export::<Provider<0>>(),
        <SourceModule as BatchExport<Provider<1>>>::EXPORT,
        <SourceModule as FoldExport<Provider<2>>>::EXPORT,
    ];
    #[test]
    fn keep_their_factory_methods_and_destructor() {
        let root = traitport::Root::new(&EXPORTS);
        let image = unsafe { root.module() };
        {
            let scalar = SourceModule::bind(image).unwrap().open();
            assert_eq!(scalar.add(1, 3), 4);
            let rows = SourceBatchModule::try_from(image).unwrap().open();
            let mut result = [0];
            rows.add(&[1], &[3], &mut result);
            assert_eq!(result, [6]);
            let folded = SourceFoldModule::try_from(image).unwrap().open();
            assert_eq!(folded.origin(), 2);
            assert_eq!(folded.add(1, &[3, 4]), 16);
        }
        assert_eq!(DROPS.each_ref().map(|n| n.load(Ordering::Relaxed)), [1; 3]);
    }
}
