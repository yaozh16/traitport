//! Exercise real factories, provider-specific codecs and native arguments through the u64 table.
use traitport::{interface, U64State};

#[interface(u64_state, id = "tests.u64-price", version = 1)]
trait Price {
    fn quote(&self, base: u64) -> u64;
    fn open(encoded: u64) -> Self;
    fn apply(&self, values: &[u16], out: &mut [u64]);
}

#[derive(Clone, Copy)]
struct Offset(u64);
impl U64State for Offset {
    fn into_u64(self) -> u64 {
        self.0.rotate_left(13)
    }
    fn from_u64(word: u64) -> Self {
        Self(word.rotate_right(13))
    }
}
impl Price for Offset {
    fn open(encoded: u64) -> Self {
        Self(!encoded)
    }
    fn quote(&self, base: u64) -> u64 {
        base.wrapping_add(self.0)
    }
    fn apply(&self, values: &[u16], out: &mut [u64]) {
        for (dst, value) in out.iter_mut().zip(values) {
            *dst = self.quote((*value).into());
        }
    }
}

traitport::export!(heap, u64_state; PriceModule => Offset);

#[test]
fn the_factory_and_method_share_the_origin_codec() {
    let root = traitport_root_v1();
    let image = unsafe { root.module() };
    let module = PriceU64Module::try_from(image).unwrap();
    let inputs = [0, 1, u64::MAX, 1 << 63];
    let mut objects: Vec<_> = inputs.iter().map(|&v| module.open(v)).collect();
    objects.reverse();
    for (object, seed) in objects.into_iter().zip(inputs.into_iter().rev()) {
        let expected = (!seed).wrapping_add(1);
        assert_eq!(object.quote(1), expected);
        let mut out = [0; 2];
        object.apply(&[0, 1], &mut out);
        assert_eq!(out, [!seed, expected]);
        assert_eq!(
            PriceHeapModule::try_from(image)
                .unwrap()
                .open(seed)
                .quote(1),
            expected
        );
        assert_eq!(
            PriceModule::bind(image).unwrap().open(seed).quote(1),
            expected
        );
    }
}

#[test]
fn an_ordinary_export_can_be_bound_without_the_u64_capability() {
    static ORIGINAL: &[traitport::__private::Export] = &[PriceModule::export::<Offset>()];
    let root = traitport::Root::new(ORIGINAL);
    let image = unsafe { root.module() };
    assert!(PriceU64Module::try_from(image).is_err());
    assert_eq!(PriceModule::bind(image).unwrap().open(u64::MAX).quote(4), 4);
}

#[test]
fn bound_methods_keep_the_factory_value_after_the_handle_is_dropped() {
    let root = traitport_root_v1();
    let module = PriceU64Module::try_from(unsafe { root.module() }).unwrap();
    let (quote, apply) = {
        let object = module.open(1 << 63);
        (object.bind_quote(), object.bind_apply())
    };
    let cost = !(1u64 << 63);
    assert_eq!(quote(2), cost.wrapping_add(2));
    let mut out = [0; 2];
    apply(&[2, 5], &mut out);
    assert_eq!(out, [cost.wrapping_add(2), cost.wrapping_add(5)]);
}
