//! Verify native text callback ownership across generated method and storage bindings.
use traitport::{interface, TextVisitor};
use std::{cell::RefCell, rc::Rc};

#[interface(batch, fold, id = "test.catalog", version = 1)]
trait Catalog {
    fn open(number: usize) -> Self;
    fn emit(&self, number: usize, visitor: traitport::TextVisitor<'_>);
    fn replace(&mut self, visitor: TextVisitor<'_>);
}

struct Store(String);
impl Catalog for Store {
    fn open(number: usize) -> Self {
        Self(format!("label {number}"))
    }

    fn emit(&self, number: usize, mut visitor: TextVisitor<'_>) {
        for text in [self.0.as_str(), "", "茶\0🎧"].into_iter().take(number) {
            visitor.visit(text);
        }
    }

    fn replace(&mut self, mut visitor: TextVisitor<'_>) {
        // A local value and the updated object's string are both valid during their visits.
        let previous = std::mem::replace(&mut self.0, String::from("次"));
        visitor.visit(&previous);
        visitor.visit(&self.0);
    }
}

traitport::export!(buffered, packed, heap, transient; CatalogModule => Store);

#[test]
fn owned_and_bound_calls_visit_local_and_object_text_in_order() {
    let root = traitport_root_v1();
    let image = unsafe { root.module() };
    let mut object = CatalogModule::bind(image).unwrap().open(7);
    let received = Rc::new(RefCell::new(Vec::new()));
    let mut collect = |s: &str| received.borrow_mut().push(s.to_owned());
    {
        let call = object.bind_emit();
        call(0, TextVisitor::new(&mut collect));
        assert!(received.borrow().is_empty());
        call(3, TextVisitor::new(&mut collect));
    }
    object.replace(TextVisitor::new(&mut collect));
    let heap = CatalogHeapModule::try_from(image).unwrap().open(8);
    let buffered = CatalogBufferedModule::<2>::try_from(image).unwrap().open(9);
    let mut packed = CatalogPackedModule::try_from(image).unwrap().collection(1);
    let row = packed.open(10);
    // A separate visitor can reenter another live object on the same thread.
    heap.emit(
        1,
        TextVisitor::new(&mut |s| {
            collect(s);
            buffered.emit(1, TextVisitor::new(&mut collect));
        }),
    );
    packed.emit(row, 1, TextVisitor::new(&mut collect));
    assert_eq!(
        *received.borrow(),
        [
            "label 7",
            "",
            "茶\0🎧",
            "label 7",
            "次",
            "label 8",
            "label 9",
            "label 10"
        ]
    );
}

#[interface(id = "test.catalog", version = 1)]
trait BytesCatalog {
    fn open(number: usize) -> Self;
    fn emit(&self, number: usize, output: &mut [u8]);
    fn replace(&mut self, output: &mut [u8]);
}

#[test]
fn transient_and_bulk_bindings_forward_visitors_without_changing_the_contract() {
    let root = traitport_root_v1();
    let image = unsafe { root.module() };
    assert!(BytesCatalogModule::bind(image).is_err());
    let mut output = Vec::new();
    let mut save = |s: &str| output.push(s.to_owned());
    CatalogTransient::try_from(image)
        .unwrap()
        .emit((11,), (1, TextVisitor::new(&mut save)));
    CatalogBatchModule::try_from(image)
        .unwrap()
        .open(12)
        .emit(1, TextVisitor::new(&mut save));
    CatalogFoldModule::try_from(image)
        .unwrap()
        .open(13)
        .emit(1, TextVisitor::new(&mut save));
    assert_eq!(output, ["label 11", "label 12", "label 13"]);
}
