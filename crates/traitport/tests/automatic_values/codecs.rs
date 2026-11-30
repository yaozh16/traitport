//! Native negotiation must retain observable custom codec behavior and complete frames.
use traitport::{interface, AbiOwned, AbiValue, Root};
use std::sync::atomic::{AtomicUsize, Ordering};

static ENCODED: AtomicUsize = AtomicUsize::new(0);
static DECODED: AtomicUsize = AtomicUsize::new(0);

struct Counted(u64);
impl AbiValue for Counted {
    const INDEPENDENT_ENCODING: bool = true;
    fn descriptor() -> String {
        u64::descriptor()
    }
    fn encode(&self, output: &mut Vec<u8>) {
        ENCODED.fetch_add(1, Ordering::SeqCst);
        self.0.encode(output);
    }
    fn decode(input: &mut &[u8]) -> Self {
        DECODED.fetch_add(1, Ordering::SeqCst);
        Self(u64::decode(input))
    }
}

#[interface(id = "test.automatic.effects", version = 1)]
trait Custom {
    fn echo(&self, value: Counted) -> Counted;
}
#[interface(id = "test.automatic.effects", version = 1)]
trait Primitive {
    fn echo(&self, value: u64) -> u64;
}
#[repr(C)]
#[derive(AbiOwned)]
struct Wrapped {
    value: Counted,
}
#[interface(id = "test.automatic.wrapped-effects", version = 1)]
trait Nested {
    fn echo(&self, value: Wrapped) -> Wrapped;
}

#[derive(Default)]
struct Store;
impl Custom for Store {
    fn echo(&self, value: Counted) -> Counted {
        value
    }
}
impl Primitive for Store {
    fn echo(&self, value: u64) -> u64 {
        value
    }
}
impl Nested for Store {
    fn echo(&self, value: Wrapped) -> Wrapped {
        value
    }
}

fn effects() -> (usize, usize) {
    (
        ENCODED.swap(0, Ordering::SeqCst),
        DECODED.swap(0, Ordering::SeqCst),
    )
}

#[test]
fn equal_primitive_descriptors_do_not_authorize_skipping_custom_codecs() {
    assert!(Counted::NATIVE.is_none());
    assert!(Wrapped::NATIVE.is_none());
    static CUSTOM: &[traitport::__private::Export] = &[CustomModule::export::<Store>()];
    static PRIMITIVE: &[traitport::__private::Export] = &[PrimitiveModule::export::<Store>()];
    static NESTED: &[traitport::__private::Export] = &[NestedModule::export::<Store>()];
    assert_eq!(effects(), (0, 0));
    let root = Root::new(CUSTOM);
    let object = CustomModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert_eq!(object.echo(Counted(17)).0, 17);
    assert_eq!(effects(), (2, 2));

    let object = PrimitiveModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert_eq!(object.echo(u64::MAX), u64::MAX);
    assert_eq!(effects(), (1, 1));

    let root = Root::new(PRIMITIVE);
    let object = CustomModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert_eq!(object.echo(Counted(23)).0, 23);
    assert_eq!(effects(), (1, 1));

    let root = Root::new(NESTED);
    let object = NestedModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert_eq!(object.echo(Wrapped { value: Counted(31) }).value.0, 31);
    assert_eq!(effects(), (2, 2));
}

struct Framed(u64);
impl AbiValue for Framed {
    fn descriptor() -> String {
        u64::descriptor()
    }
    fn encode(&self, output: &mut Vec<u8>) {
        assert_eq!(output.len(), 9);
        self.0.encode(output);
    }
    fn decode(input: &mut &[u8]) -> Self {
        assert_eq!(input.len(), 17);
        Self(u64::decode(input))
    }
}
#[interface(id = "test.automatic.frames", version = 1)]
trait FramedCall {
    fn sum(&self, left: &str, number: Framed, right: &str) -> u64;
}
#[interface(id = "test.automatic.frames", version = 1)]
trait PlainCall {
    fn sum(&self, left: &str, number: u64, right: &str) -> u64;
}
impl FramedCall for Store {
    fn sum(&self, left: &str, number: Framed, right: &str) -> u64 {
        number.0 + left.len() as u64 + right.len() as u64
    }
}
impl PlainCall for Store {
    fn sum(&self, left: &str, number: u64, right: &str) -> u64 {
        number + left.len() as u64 + right.len() as u64
    }
}

#[test]
fn a_context_dependent_codec_retains_the_whole_request_on_both_sides() {
    static FRAMED: &[traitport::__private::Export] = &[FramedCallModule::export::<Store>()];
    static PLAIN: &[traitport::__private::Export] = &[PlainCallModule::export::<Store>()];
    for exports in [FRAMED, PLAIN] {
        let root = Root::new(exports);
        let framed = FramedCallModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        assert_eq!(framed.sum("x", Framed(40), "y"), 42);
        let plain = PlainCallModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        assert_eq!(plain.sum("x", 40, "y"), 42);
    }
}
