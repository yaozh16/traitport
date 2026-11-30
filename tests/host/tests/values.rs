//! Real shared-library ownership transfer, including use after producer image release.
use traitport::{
    data::{String, Vec},
    Library,
};
use std::alloc::{GlobalAlloc, Layout, System};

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
trait Documents {
    fn address(&self, value: &Document) -> usize;
    fn exchange(&mut self, value: Document) -> Document;
    fn build(&self, seed: u64) -> Document;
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
