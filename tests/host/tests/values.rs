//! Real shared-library ownership transfer, including use after producer image release.
use std::alloc::{GlobalAlloc, Layout, System};
use traitport::{
    data::{String, Vec},
    Library,
};

// Deliberately give the host a different Rust allocation layout. Stable containers
// must use their declared system domain, never transfer a Rust-global allocation.
struct Prefixed;
fn prefixed(layout: Layout) -> (Layout, usize) {
    Layout::new::<usize>().extend(layout).unwrap()
}
unsafe impl GlobalAlloc for Prefixed {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let (allocation, offset) = prefixed(layout);
        let pointer = unsafe { System.alloc(allocation) };
        if pointer.is_null() {
            pointer
        } else {
            unsafe { pointer.add(offset) }
        }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        let (allocation, offset) = prefixed(layout);
        unsafe { System.dealloc(pointer.sub(offset), allocation) };
    }
}
#[global_allocator]
static ALLOCATOR: Prefixed = Prefixed;

const PLUGIN: &str = env!("CARGO_CDYLIB_FILE_TRAITPORT_TEST_PLUGIN_traitport_test_plugin");

#[repr(C)]
#[derive(traitport::AbiOwned)]
struct Document {
    text: String,
    nested: Vec<Vec<String>>,
    numbers: Vec<u64>,
    original: usize,
}
#[traitport::interface(id = "test.owned-values", version = 1)]
#[traitport::binding_strategy = "auto"]
trait Documents {
    fn address(&self, value: &Document) -> usize;
    fn exchange(&mut self, value: Document) -> Document;
    fn build(&self, seed: u64) -> Document;
    fn number(&self, value: &Document, index: Option<usize>) -> Result<u64, usize>;
}

#[test]
fn allocations_move_and_nested_fields_survive_image_unload() {
    let (mut first, second) = {
        let image = unsafe { Library::open(PLUGIN) }.unwrap();
        let mut object = DocumentsModule::bind(image.module()).unwrap().create();
        let value = object.build(41);
        #[cfg(any(unix, windows))]
        {
            assert_eq!(value.text.as_ptr() as usize, value.original);
            assert_eq!(value.text.capacity(), 128);
        }
        #[cfg(any(unix, windows))]
        assert_eq!(object.address(&value), value.original);
        let original = value.text.as_ptr();
        let value = object.exchange(value);
        #[cfg(any(unix, windows))]
        assert_eq!(value.text.as_ptr(), original);
        assert_eq!(value.numbers, [41, 42, 99]);
        (value, object.build(7))
    };
    // The object, binding and Library have all gone. Move out fields independently,
    // then grow them so both original and replacement storage are released locally.
    let mut extracted = first.nested.pop().unwrap();
    assert!(extracted.is_empty());
    extracted.push("after unload".into());
    let mut tag = first.nested.pop().unwrap().pop().unwrap();
    tag.push_str(" and a longer suffix after unload");
    assert!(tag.starts_with("second"));
    first.text.push_str(" grows beyond its original allocation");
    first.numbers.extend(0..512);
    assert_eq!(second.text, "跨库 owned text");
    assert_eq!(second.numbers, [7, 8]);
    assert_eq!(second.nested[0][0], "first");
    drop(first);
    assert_eq!(extracted[0], "after unload");
    drop(second);
    assert!(tag.ends_with("after unload"));
}

// The same id and method count do not authorize a different host signature.
#[traitport::interface(id = "test.owned-values", version = 1)]
#[traitport::binding_strategy = "auto"]
#[allow(dead_code)]
trait WrongSeed {
    fn address(&self, value: &Document) -> usize;
    fn exchange(&mut self, value: Document) -> Document;
    fn build(&self, seed: u32) -> Document;
    fn number(&self, value: &Document, index: Option<usize>) -> Result<u64, usize>;
}

#[cfg(target_has_atomic = "ptr")]
#[test]
fn image_bindings_are_shared_only_within_one_image_and_host_contract() {
    let image = unsafe { Library::open(PLUGIN) }.unwrap();
    let module = image.module();
    let factory = DocumentsModule::bind(module).unwrap();
    let object = factory.create();
    drop(factory);
    assert!(WrongSeedModule::bind(module).is_err());
    let again = DocumentsModule::bind(module).unwrap();
    assert!(std::ptr::eq(&*object.owner.binding, &*again.binding));
    again.with_object(|scoped| {
        assert!(std::ptr::eq(scoped.owner.binding, &*again.binding));
        assert_eq!(scoped.build(8).numbers, [8, 9]);
    });
    let other = unsafe { Library::open(PLUGIN) }.unwrap();
    let factory = DocumentsModule::bind(other.module()).unwrap();
    assert!(!std::ptr::eq(&*again.binding, &*factory.binding));
    drop(factory);
    drop(other);
    assert_eq!(object.build(7).numbers, [7, 8]);
}

#[cfg(target_has_atomic = "ptr")]
#[test]
fn concurrent_first_binds_publish_one_table() {
    let image = unsafe { Library::open(PLUGIN) }.unwrap();
    let module = image.module();
    let gate = std::sync::Barrier::new(4);
    std::thread::scope(|scope| {
        let handles: std::vec::Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    gate.wait();
                    DocumentsModule::bind(module).unwrap()
                })
            })
            .collect();
        let mut handles = handles.into_iter();
        let first = handles.next().unwrap().join().unwrap();
        for handle in handles {
            let other = handle.join().unwrap();
            assert!(std::ptr::eq(&*first.binding, &*other.binding));
        }
    });
}

// Keep the interface and outer field types identical. Only the leaf type changes.
mod different_leaf {
    use traitport::data::Vec;

    #[repr(C)]
    #[derive(traitport::AbiOwned)]
    struct Document {
        text: traitport::data::String,
        nested: Vec<Vec<u64>>,
        numbers: Vec<u64>,
        original: usize,
    }

    #[traitport::interface(id = "test.owned-values", version = 1)]
    #[traitport::binding_strategy = "auto"]
    #[allow(dead_code)]
    trait Documents {
        fn address(&self, value: &Document) -> usize;
        fn exchange(&mut self, value: Document) -> Document;
        fn build(&self, seed: u64) -> Document;
        fn number(&self, value: &Document, index: Option<usize>) -> Result<u64, usize>;
    }

    #[test]
    fn binding_rejects_a_different_nested_element() {
        let image = unsafe { traitport::Library::open(super::PLUGIN) }.unwrap();
        let module = image.module();
        assert!(super::DocumentsModule::bind(module).is_ok());
        assert!(DocumentsModule::bind(module).is_err());
    }
}

#[test]
fn one_proxy_works_with_generic_borrowed_and_boxed_callers() {
    fn first<T: Documents>(store: &T) -> u64 {
        store.build(10).numbers[0]
    }
    let image = unsafe { Library::open(PLUGIN) }.unwrap();
    let store = DocumentsModule::bind(image.module()).unwrap().create();
    assert_eq!(first(&store), 10);
    let borrowed: &dyn Documents = &store;
    assert_eq!(borrowed.build(20).numbers[0], 20);
    let boxed: Box<dyn Documents + '_> = Box::new(store);
    assert_eq!(boxed.build(30).numbers[0], 30);
}

#[test]
fn optional_index_and_lookup_result_cross_the_library_boundary() {
    let image = unsafe { Library::open(PLUGIN) }.unwrap();
    let store = DocumentsModule::bind(image.module()).unwrap().create();
    let doc = store.build(40);
    assert_eq!(store.number(&doc, None), Ok(40));
    assert_eq!(store.number(&doc, Some(1)), Ok(41));
    assert_eq!(store.number(&doc, Some(2)), Err(2));
}
