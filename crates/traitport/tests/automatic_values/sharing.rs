//! Shared method bindings preserve object ownership, image borrows and per-bind negotiation.
use traitport::{data::String, interface, Root};
use std::cell::Cell;

#[interface(id = "test.shared-methods", version = 1)]
trait Text {
    fn replace(&mut self, text: String) -> String;
    fn value(&self) -> String;
    fn length(&self) -> usize;
    fn address(&self, value: &u64) -> usize;
}

#[derive(Default)]
struct Store(String);
thread_local! { static DROPS: Cell<usize> = const { Cell::new(0) }; }

impl Drop for Store {
    fn drop(&mut self) {
        DROPS.with(|count| count.set(count.get() + 1));
    }
}
impl Text for Store {
    fn replace(&mut self, text: String) -> String {
        std::mem::replace(&mut self.0, text)
    }
    fn value(&self) -> String {
        self.0.clone()
    }
    fn length(&self) -> usize {
        self.0.len()
    }
    fn address(&self, value: &u64) -> usize {
        value as *const u64 as usize
    }
}

static AUTOMATIC: &[traitport::__private::Export] = &[TextModule::export::<Store>()];
static SCALAR: &[traitport::__private::Export] = &[TextModule::export_scalar::<Store>()];
static LEGACY: &[traitport::__private::Export] = &[TextModule::export_legacy::<Store>()];

#[test]
fn objects_survive_module_moves_and_drops_for_all_transports() {
    for exports in [AUTOMATIC, SCALAR, LEGACY] {
        let before = DROPS.with(Cell::get);
        let root = Root::new(exports);
        let binding = TextModule::bind(unsafe { root.module() }).unwrap();
        let mut first = binding.create();
        // Move the module after its first object exists, then retire the module.
        let moved = Box::new(binding);
        let mut second = moved.create();
        drop(moved);
        for text in ["short".to_owned(), "长字符串".repeat(80), "".to_owned()] {
            first.replace(text.as_str().into());
            assert_eq!(first.value().as_str(), text);
            assert_eq!(first.length(), text.len());
            assert_eq!(second.value().as_str(), "");
        }
        second.replace("survivor".into());
        drop(first);
        assert_eq!(DROPS.with(Cell::get), before + 1);
        assert_eq!(second.value().as_str(), "survivor");
        drop(second);
        assert_eq!(DROPS.with(Cell::get), before + 2);
        // The temporary binding is dropped at the end of this statement.
        let object = TextModule::bind(unsafe { root.module() }).unwrap().create();
        assert_eq!(object.length(), 0);
        drop(object);
        assert_eq!(DROPS.with(Cell::get), before + 3);
    }
}

#[test]
fn simultaneous_bindings_keep_their_own_transport_decisions() {
    let automatic = Root::new(AUTOMATIC);
    let legacy = Root::new(LEGACY);
    let native = TextModule::bind(unsafe { automatic.module() })
        .unwrap()
        .create();
    let encoded = TextModule::bind(unsafe { legacy.module() })
        .unwrap()
        .create();
    let value = 197u64;
    let original = &value as *const u64 as usize;
    assert_eq!(native.address(&value), original);
    assert_ne!(encoded.address(&value), original);
    drop(encoded);
    assert_eq!(native.address(&value), original);
}

#[test]
fn module_bindings_remain_send_and_sync() {
    fn send_sync<T: Send + Sync>(_: &T) {}
    let root = Root::new(AUTOMATIC);
    let binding = TextModule::bind(unsafe { root.module() }).unwrap();
    send_sync(&binding);
    // Only the binding crosses threads. Opaque provider objects remain local.
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..4)
            .map(|i| {
                let binding = &binding;
                scope.spawn(move || {
                    let mut object = binding.create();
                    object.replace(format!("thread {i}").as_str().into());
                    object.value()
                })
            })
            .collect();
        for (i, job) in jobs.into_iter().enumerate() {
            assert_eq!(job.join().unwrap().as_str(), format!("thread {i}"));
        }
    });
}
