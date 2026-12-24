//! Bind the same contract across independently selected host and provider strategies.
use std::sync::atomic::{AtomicUsize, Ordering};
use traitport::Root;

static DROPS: AtomicUsize = AtomicUsize::new(0);

#[derive(Default)]
struct State(u64);

impl Drop for State {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

// Each expansion has its own generated handles, table and destructor.
macro_rules! component {
    ($name:ident, $strategy:tt) => {
        mod $name {
            use super::State;

            #[traitport::interface(id = "strategy.accumulator", version = 1)]
            #[traitport::binding_strategy = $strategy]
            pub trait Accumulator {
                fn add(&mut self, value: u64) -> u64;
                fn read(&self) -> u64;
            }

            impl Accumulator for State {
                fn add(&mut self, value: u64) -> u64 {
                    self.0 += value;
                    self.0
                }

                fn read(&self) -> u64 {
                    self.0
                }
            }

            type Factory = AccumulatorModule<'static>;
            pub const EXPORTS: &[&[traitport::__private::Export]] = &[
                &[Factory::export::<State>()],
                &[Factory::export_scalar::<State>()],
                &[Factory::export_legacy::<State>()],
            ];

            pub fn exercise(module: traitport::Module<'_>) {
                fn send_sync<T: Send + Sync>(_: &T) {}
                let binding = AccumulatorModule::bind(module).unwrap();
                send_sync(&binding);
                let mut first = binding.create();
                let mut second = binding.create();
                let result = binding.with_object(|outer| {
                    assert_eq!(outer.add(3), 3);
                    binding.with_object(|inner| assert_eq!(inner.add(5), 5));
                    outer.read()
                });
                assert_eq!(result, 3);
                drop(binding);
                assert_eq!(first.add(42), 42);
                assert_eq!(second.read(), 0);
                drop(first);
                assert_eq!(second.add(7), 7);
                let mut scalar = AccumulatorScalarModule::bind(module).unwrap().create();
                assert_eq!(scalar.add(9), 9);
                assert_eq!(second.read(), 7);
            }
        }
    };
}

component!(standard, "std");
component!(inline, "lightweight");
component!(automatic, "auto");

#[test]
fn independent_strategies_preserve_dispatch_and_ownership() {
    assert_eq!(
        size_of::<automatic::AccumulatorObject>(),
        size_of::<standard::AccumulatorObject>()
    );
    assert_eq!(
        size_of::<automatic::AccumulatorModule>(),
        size_of::<standard::AccumulatorModule>()
    );
    #[cfg(target_has_atomic = "ptr")]
    assert!(size_of::<inline::AccumulatorObject>() > size_of::<automatic::AccumulatorObject>());
    for provider in [standard::EXPORTS, inline::EXPORTS, automatic::EXPORTS] {
        for exports in provider {
            let before = DROPS.load(Ordering::Relaxed);
            let root = Root::new(exports);
            let module = unsafe { root.module() };
            standard::exercise(module);
            inline::exercise(module);
            automatic::exercise(module);
            // Each host used two owned objects, two scoped objects and one scalar object.
            assert_eq!(DROPS.load(Ordering::Relaxed) - before, 15);
        }
    }
}

#[traitport::interface(id = "strategy.labels", version = 1)]
#[traitport::binding_strategy = "auto"]
trait Labels {
    #[traitport(view = with_label)]
    fn label(&self) -> String;
}

#[derive(Default)]
struct Store;

impl Labels for Store {
    fn label(&self) -> String {
        String::from("label")
    }
}

static STORE_DROPS: AtomicUsize = AtomicUsize::new(0);

impl Drop for Store {
    fn drop(&mut self) {
        STORE_DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn auto_borrows_the_table_and_destroys_only_the_scoped_state() {
    const EXPORTS: &[traitport::__private::Export] = &[LabelsModule::export::<Store>()];
    let root = Root::new(EXPORTS);
    let binding = LabelsModule::bind(unsafe { root.module() }).unwrap();
    let owned = binding.create();
    let outside = String::from("caller");
    let result = binding.with_object(|object| {
        #[cfg(target_has_atomic = "ptr")]
        {
            // A scoped owner holds a plain borrow of the exact same metadata.
            let borrowed: &traitport::__private::ValueBinding<'_, 1> = object.owner.binding;
            assert!(std::ptr::eq(&*binding.binding, borrowed));
            assert!(std::ptr::eq(&*owned.owner.binding, borrowed));
        }
        object.with_label(|label| {
            assert_eq!(label, "label");
            outside.as_str()
        })
    });
    assert_eq!(result, "caller");
    assert_eq!(STORE_DROPS.load(Ordering::Relaxed), 1);
    #[cfg(panic = "unwind")]
    {
        let failed = std::panic::catch_unwind(|| {
            binding.with_object(|object| object.with_label(|_| panic!("host callback")));
        });
        assert!(failed.is_err());
        assert_eq!(STORE_DROPS.load(Ordering::Relaxed), 2);
    }
    drop(binding);
    assert_eq!(owned.label(), "label");
    drop(owned);
    assert_eq!(
        STORE_DROPS.load(Ordering::Relaxed),
        2 + usize::from(cfg!(panic = "unwind"))
    );
}

#[traitport::interface(id = "strategy.factory", version = 1)]
#[traitport::binding_strategy = "auto"]
trait Factory {
    fn start(seed: u64) -> Self;
    fn read(&self) -> u64;
}

struct Pair(u64, u64);

impl Factory for Pair {
    fn start(seed: u64) -> Self {
        Self(seed, 1)
    }
    fn read(&self) -> u64 {
        self.0 + self.1
    }
}

#[test]
fn auto_factory_supports_state_larger_than_one_word() {
    const EXPORTS: &[traitport::__private::Export] = &[FactoryModule::export::<Pair>()];
    let root = Root::new(EXPORTS);
    let factory = FactoryModule::bind(unsafe { root.module() }).unwrap();
    assert_eq!(factory.start(41).read(), 42);
}
