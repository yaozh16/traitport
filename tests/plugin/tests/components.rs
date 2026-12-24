//! Bind components whose providers and consumers select strategies independently.
use core::sync::atomic::{AtomicUsize, Ordering};

#[traitport::interface(id = "components.cache", version = 1)]
#[cfg_attr(
    all(feature = "fast-cache", target_os = "linux"),
    traitport::binding_strategy = "lightweight"
)]
trait Cache {
    fn add(&mut self, step: u64) -> u64;
}

#[traitport::interface(id = "components.database", version = 1)]
#[traitport::binding_strategy = "std"]
trait Database {
    fn read(&self) -> u64;
}

#[traitport::interface(id = "components.logger", version = 1)]
#[cfg_attr(feature = "fast-log", traitport::binding_strategy = "lightweight")]
trait Logger {
    fn log(&self, text: &str) -> usize;
}

#[traitport::interface(id = "components.counter", version = 1)]
#[traitport::binding_strategy = "lightweight"]
trait Counter {
    fn start(seed: u64) -> Self;
    fn offset(&self) -> usize;
    fn read(&self) -> u64;
}

static DROPS: AtomicUsize = AtomicUsize::new(0);

#[derive(Default)]
#[repr(align(128))]
struct State(u64);

impl Cache for State {
    fn add(&mut self, step: u64) -> u64 {
        self.0 += step;
        self.0
    }
}

impl Database for State {
    fn read(&self) -> u64 {
        self.0
    }
}

impl Counter for State {
    fn start(seed: u64) -> Self {
        Self(seed)
    }
    fn offset(&self) -> usize {
        self as *const Self as usize % align_of::<Self>()
    }
    fn read(&self) -> u64 {
        self.0
    }
}

impl Drop for State {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Default)]
struct Sink;

impl Logger for Sink {
    fn log(&self, text: &str) -> usize {
        text.len()
    }
}

traitport::export!(CacheModule => State, DatabaseModule => State, LoggerModule => Sink, CounterModule => State);

// A separate consumer may choose different policies for the same contracts.
mod consumer {
    #[traitport::interface(id = "components.cache", version = 1)]
    #[traitport::binding_strategy = "auto"]
    pub trait Cache {
        fn add(&mut self, step: u64) -> u64;
    }

    #[traitport::interface(id = "components.database", version = 1)]
    #[traitport::binding_strategy = "lightweight"]
    pub trait Database {
        fn read(&self) -> u64;
    }
}

#[test]
fn components_keep_independent_bindings_and_destroy_their_own_state() {
    use consumer::{Cache as _, Database as _};
    let root = traitport_root_v1();
    let module = unsafe { root.module() };
    let mut cache = CacheModule::bind(module).unwrap().create();
    let database = DatabaseModule::bind(module).unwrap().create();
    let log = LoggerModule::bind(module).unwrap().create();
    let counter = CounterModule::bind(module).unwrap().start(81);

    // All three value interfaces have one method. Only an inline binding
    // stores its method metadata inside the object on pointer-atomic targets.
    #[cfg(target_has_atomic = "ptr")]
    {
        let shared = 2 * size_of::<usize>();
        assert_eq!(size_of_val(&database), shared);
        assert_eq!(
            size_of_val(&cache) > shared,
            cfg!(all(feature = "fast-cache", target_os = "linux"))
        );
        assert_eq!(size_of_val(&log) > shared, cfg!(feature = "fast-log"));
    }
    assert_eq!(cache.add(40), 40);
    assert_eq!(database.read(), 0);
    assert_eq!(log.log("abc"), 3);
    assert_eq!(counter.offset(), 0);
    assert_eq!(counter.read(), 81);
    assert_eq!(cache.add(2), 42);
    let mut other = consumer::CacheModule::bind(module).unwrap().create();
    assert_eq!(other.add(7), 7);
    let view = consumer::DatabaseModule::bind(module).unwrap().create();
    assert_eq!(view.read(), 0);
    drop((cache, database, counter, other, view));
    assert_eq!(DROPS.load(Ordering::Relaxed), 5);
}
