//! Exercise field shapes and nested ownership through generated default bindings.
use traitport::{
    data::{String, Vec},
    interface, AbiOwned, AbiValue, Root,
};

#[repr(C)]
#[derive(AbiOwned, Debug, PartialEq)]
struct Unit;
#[repr(C)]
#[derive(AbiOwned, Debug, PartialEq)]
struct Empty {}
#[repr(C)]
#[derive(AbiOwned, Debug, PartialEq)]
struct EmptyTuple();
#[repr(C)]
#[derive(AbiOwned, Debug, PartialEq)]
struct Tuple(String, Vec<u64>);

#[interface(id = "test.automatic.shapes", version = 1)]
trait Shapes {
    fn unit(&self, input: Unit) -> Unit;
    fn empty(&self, input: Empty) -> Empty;
    fn empty_tuple(&self, input: EmptyTuple) -> EmptyTuple;
    fn tuple(&self, input: Tuple) -> Tuple;
    fn nested(&self, input: Vec<Vec<String>>) -> Vec<Vec<String>>;
    fn rows(&self, input: &[Tuple]) -> u64;
}
#[derive(Default)]
struct Store;
static MODERN: &[traitport::__private::Export] = &[ShapesModule::export::<Store>()];
static LEGACY: &[traitport::__private::Export] = &[ShapesModule::export_legacy::<Store>()];
impl Shapes for Store {
    fn unit(&self, input: Unit) -> Unit {
        input
    }
    fn empty(&self, input: Empty) -> Empty {
        input
    }
    fn empty_tuple(&self, input: EmptyTuple) -> EmptyTuple {
        input
    }
    fn tuple(&self, input: Tuple) -> Tuple {
        input
    }
    fn nested(&self, input: Vec<Vec<String>>) -> Vec<Vec<String>> {
        input
    }
    fn rows(&self, input: &[Tuple]) -> u64 {
        input.iter().flat_map(|row| row.1.iter()).copied().sum()
    }
}

#[test]
fn empty_and_tuple_records_round_trip_through_modern_and_legacy_tables() {
    for exports in [MODERN, LEGACY] {
        let root = Root::new(exports);
        let object = ShapesModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        let service: &dyn Shapes = &object;
        assert_eq!(service.unit(Unit), Unit);
        assert_eq!(service.empty(Empty {}), Empty {});
        assert_eq!(service.empty_tuple(EmptyTuple()), EmptyTuple());
        let tuple = service.tuple(Tuple("tuple".into(), [3, 5, 8].into()));
        assert_eq!(tuple, Tuple("tuple".into(), [3, 5, 8].into()));
        assert_eq!(service.rows(&[tuple]), 16);
        assert_eq!(service.rows(&[]), 0);
    }
    assert!(Unit::NATIVE.is_some());
    assert!(Empty::NATIVE.is_some());
    assert!(EmptyTuple::NATIVE.is_some());
}

#[test]
#[cfg(any(unix, windows))]
fn nested_vectors_keep_every_nonempty_allocation_when_moved() {
    let root = Root::new(MODERN);
    let object = ShapesModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let input: Vec<Vec<String>> = [
        [String::from("alpha"), String::from("世界")].into(),
        Vec::new(),
        [String::from("omega")].into(),
    ]
    .into();
    let addresses = |rows: &Vec<Vec<String>>| {
        [
            rows.as_ptr() as usize,
            rows[0].as_ptr() as usize,
            rows[0][0].as_ptr() as usize,
            rows[0][1].as_ptr() as usize,
            rows[2].as_ptr() as usize,
            rows[2][0].as_ptr() as usize,
        ]
    };
    let before = addresses(&input);
    let result = object.nested(input);
    assert_eq!(addresses(&result), before);
    assert_eq!(result[0], ["alpha", "世界"]);
    assert!(result[1].is_empty());
    assert_eq!(result[2], ["omega"]);
}
