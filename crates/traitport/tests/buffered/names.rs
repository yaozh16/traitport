//! Business methods and collection management can use the same names independently.
#[traitport::interface(id = "test.collection-names", version = 1)]
trait Entry {
    fn create(value: u64) -> Self;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
    fn push(&mut self, value: u64);
    fn try_push(&self, value: u64) -> u64;
    fn with_capacity(&self, value: u64) -> u64;
}
struct Value(u64);
impl Entry for Value {
    fn create(value: u64) -> Self {
        Self(value)
    }
    fn len(&self) -> usize {
        self.0 as usize
    }
    fn is_empty(&self) -> bool {
        self.0 == 0
    }
    fn push(&mut self, value: u64) {
        self.0 += value;
    }
    fn try_push(&self, value: u64) -> u64 {
        self.0 + value
    }
    fn with_capacity(&self, value: u64) -> u64 {
        self.0 * value
    }
}
#[test]
fn management_trait_does_not_reserve_business_method_names() {
    static EXPORTS: [traitport::__private::Export; 1] = [EntryModule::export_buffered::<Value>()];
    let root = traitport::Root::new(&EXPORTS);
    let module = EntryBufferedModule::<1>::try_from(unsafe { root.module() }).unwrap();
    macro_rules! exercise {
        ($ty:ty) => {{
            let mut values = <$ty as traitport::ObjectStore>::with_capacity(0);
            assert!(traitport::ObjectStore::is_empty(&values));
            assert!(traitport::ObjectStore::try_push(&mut values, module.create(10)).is_ok());
            assert_eq!(traitport::ObjectStore::len(&values), 1);
            assert_eq!(values.len(0), 10);
            assert!(!values.is_empty(0));
            values.push(0, 7);
            assert_eq!(values.try_push(0, 2), 19);
            assert_eq!(values.with_capacity(0, 3), 51);
        }};
    }
    exercise!(EntryBufferedCollection<1>);
    exercise!(EntryTaggedCollection<1>);
}
