//! Bind fixed-array contracts from an independently compiled plugin.
use traitport::{interface, Library};

#[interface(id = "test.arrays", version = 1)]
trait Arrays {
    fn create(seed: &[u64; 0x3]) -> Self;
    fn tick(&mut self, empty: &[u8; 0]) -> u64;
    fn sum(&self, values: &[u64; 17]) -> u64;
    fn wide(&self, values: &[u16; 257]) -> u64;
}

#[interface(id = "test.arrays", version = 1)]
trait WrongLength {
    fn create(seed: &[u64; 3]) -> Self;
    fn tick(&mut self, empty: &[u8; 0]) -> u64;
    fn sum(&self, values: &[u64; 18]) -> u64;
    fn wide(&self, values: &[u16; 257]) -> u64;
}

#[interface(id = "test.arrays", version = 1)]
trait WrongElement {
    fn create(seed: &[u64; 3]) -> Self;
    fn tick(&mut self, empty: &[u8; 0]) -> u64;
    fn sum(&self, values: &[u32; 17]) -> u64;
    fn wide(&self, values: &[u16; 257]) -> u64;
}

#[interface(id = "test.arrays", version = 1)]
trait SliceInstead {
    fn create(seed: &[u64; 3]) -> Self;
    fn tick(&mut self, empty: &[u8; 0]) -> u64;
    fn sum(&self, values: &[u64]) -> u64;
    fn wide(&self, values: &[u16; 257]) -> u64;
}

#[test]
fn array_arguments_cross_all_object_paths_and_keep_their_contract() {
    let file = env!("CARGO_CDYLIB_FILE_TRAITPORT_TEST_PLUGIN_traitport_test_plugin");
    let image = unsafe { Library::open(file) }.unwrap();
    let module = image.module();
    let bound = ArraysModule::bind(module).unwrap();
    let seed = [u64::MAX, 7, 13];
    let values = std::array::from_fn(|i| (i as u64).wrapping_mul(u64::MAX / 19));
    let wide = std::array::from_fn(|i| (i * 157) as u16);
    let expected = values.iter().copied().fold(19, u64::wrapping_add);
    let wide_expected = wide
        .iter()
        .fold(19, |total: u64, &v: &u16| total.wrapping_add(v.into()));
    let mut object = bound.create(&seed);
    assert_eq!(object.bind_sum()(&values), expected);
    assert_eq!(object.wide(&wide), wide_expected);
    assert_eq!(object.bind_tick()(&[]), 20);
    assert_eq!(object.sum(&values), expected.wrapping_add(1));
    let mut collection = ArraysCollection::from(bound);
    collection.create(&seed);
    assert_eq!(collection.sum(0, &values), expected);
    assert_eq!(collection.tick(0, &[]), 20);
    let heap_module = ArraysHeapModule::try_from(module).unwrap();
    let mut heap = heap_module.create(&seed);
    assert_eq!(heap.bind_sum()(&values), expected);
    assert_eq!(heap.bind_tick()(&[]), 20);
    assert_eq!(
        heap_module.bind_sum(&heap).unwrap()(&values),
        expected.wrapping_add(1)
    );
    assert_eq!(
        heap_module.bind_wide(&heap).unwrap()(&wide),
        wide_expected.wrapping_add(1)
    );
    assert_eq!(heap_module.bind_tick(&mut heap).unwrap()(&[]), 21);
    let transient = ArraysTransient::try_from(module).unwrap();
    assert_eq!(transient.sum((&seed,), (&values,)), expected);
    assert_eq!(transient.tick((&seed,), (&[],)), 20);
    assert!(WrongLengthModule::bind(module).is_err());
    assert!(WrongElementModule::bind(module).is_err());
    assert!(SliceInsteadModule::bind(module).is_err());
    assert!(WrongLengthHeapModule::try_from(module).is_err());
    assert!(WrongLengthTransient::try_from(module).is_err());
}
