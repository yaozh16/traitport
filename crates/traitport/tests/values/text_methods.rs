//! Exercise sparse method directories, return buffers and compatibility with older exports.
use traitport::__private::{Export, Slice, TextMethod, TextMethodTable};
use traitport::{interface, Root};
use std::cell::Cell;

#[interface(id = "test.text.directory", version = 1)]
trait Catalog {
    fn copies(&self) -> usize;
    fn count(&mut self, key: &str, n: u16) -> usize;
    fn clear(&mut self);
    fn title(&self, before: &str, after: &str) -> String;
}

thread_local! { static DROPS: Cell<usize> = const { Cell::new(0) }; }

#[derive(Default)]
struct Inventory(usize);
impl Drop for Inventory {
    fn drop(&mut self) {
        DROPS.with(|drops| drops.set(drops.get() + 1));
    }
}
impl Catalog for Inventory {
    fn copies(&self) -> usize {
        self.0
    }
    fn count(&mut self, key: &str, n: u16) -> usize {
        self.0 += key.len() * usize::from(n);
        self.0
    }
    fn clear(&mut self) {
        self.0 = 0;
    }
    fn title(&self, before: &str, after: &str) -> String {
        format!("{before}{}{after}", self.0)
    }
}
#[test]
fn interleaved_methods_use_one_state_and_drop_it_through_the_source_table() {
    const METHODS: &[Export] = &[CatalogModule::export_text_methods::<Inventory>()];
    const TEXT: &[Export] = &[CatalogModule::export_text::<Inventory>()];
    const SCALAR: &[Export] = &[CatalogModule::export_scalar::<Inventory>()];
    const BUFFER: &[Export] = &[CatalogModule::export::<Inventory>()];
    for exports in [METHODS, TEXT, SCALAR, BUFFER] {
        let drops = DROPS.with(Cell::get);
        let root = Root::new(exports);
        let binding = CatalogTextMethodsModule::bind(unsafe { root.module() }).unwrap();
        let mut object = binding.create();
        assert_eq!(object.count("ab", 7), 14);
        assert_eq!(object.copies(), 14);
        assert_eq!(object.title("号", "\0"), "号14\0");
        object.clear();
        assert_eq!(object.title("", "!"), "0!");
        drop(object);
        assert_eq!(DROPS.with(Cell::get), drops + 1);
    }
}

#[interface(id = "test.text.directory", version = 1)]
trait DifferentCatalog {
    fn title(&self, key: &str) -> u64;
}
impl DifferentCatalog for Inventory {
    fn title(&self, key: &str) -> u64 {
        key.len() as u64
    }
}

#[test]
fn malformed_count_and_incompatible_descriptors_fail_at_bind() {
    extern "C" fn missing() -> Slice<'static, TextMethod> {
        Slice::new(&[])
    }
    static SHORT: TextMethodTable = TextMethodTable {
        base: CatalogModule::text_table::<Inventory>(),
        methods: missing,
    };
    static BAD: &[Export] = &[unsafe {
        Export::new(
            "test.text.directory@1|traitport-values-le-v1|borrowed-text@1|method-entries@1",
            (&SHORT as *const TextMethodTable).cast(),
        )
    }];
    let root = Root::new(BAD);
    assert!(CatalogTextMethodsModule::bind(unsafe { root.module() }).is_err());
    let root = Root::new(&[const { CatalogModule::export_text_methods::<Inventory>() }]);
    assert!(DifferentCatalogTextMethodsModule::bind(unsafe { root.module() }).is_err());
    static OTHER: &[Export] = &[DifferentCatalogModule::export_text_methods::<Inventory>()];
    let root = Root::new(OTHER);
    let other = DifferentCatalogTextMethodsModule::bind(unsafe { root.module() }).unwrap();
    assert_eq!(other.create().title("ok"), 2);
}
