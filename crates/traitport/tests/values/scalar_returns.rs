//! Exercise both reply entries on one state and equivalent codecs across an interface.
use traitport::{interface, AbiValue, Root};

type Amount = i16;

#[interface(id = "test.scalar-results", version = 1)]
trait Ledger {
    fn set(&mut self, value: Amount);
    fn amount(&self) -> Amount;
    fn positive(&self) -> bool;
    fn fraction(&self, bits: u32) -> f32;
    fn price(&self, bits: u64) -> f64;
    fn offset(&self) -> isize;
    fn size(&self) -> usize;
    fn total(&self) -> u128;
    fn label(&self) -> String;
}

#[derive(Default)]
struct Entry(Amount);

impl Ledger for Entry {
    fn set(&mut self, value: Amount) {
        self.0 = value;
    }
    fn amount(&self) -> Amount {
        self.0
    }
    fn positive(&self) -> bool {
        self.0 > 0
    }
    fn fraction(&self, bits: u32) -> f32 {
        f32::from_bits(bits)
    }
    fn price(&self, bits: u64) -> f64 {
        f64::from_bits(bits)
    }
    fn offset(&self) -> isize {
        isize::MIN
    }
    fn size(&self) -> usize {
        usize::MAX
    }
    fn total(&self) -> u128 {
        u128::MAX
    }
    fn label(&self) -> String {
        self.0.to_string()
    }
}

#[test]
fn both_reply_forms_share_the_object_and_preserve_wire_bits() {
    static EXTENDED: &[traitport::__private::Export] = &[LedgerModule::export_scalar::<Entry>()];
    static ORIGINAL: &[traitport::__private::Export] = &[LedgerModule::export::<Entry>()];
    for entries in [EXTENDED, ORIGINAL] {
        let root = Root::new(entries);
        let mut ledger = LedgerScalarModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        ledger.set(i16::MIN);
        assert_eq!(ledger.amount(), i16::MIN);
        assert!(!ledger.positive());
        assert_eq!(ledger.label(), "-32768");
        ledger.set(2);
        assert!(ledger.positive());
        assert_eq!(ledger.fraction(0xffc0_0029).to_bits(), 0xffc0_0029);
        assert_eq!(ledger.price(0x8000_0000_0000_0000).to_bits(), 1 << 63);
        assert_eq!(ledger.offset(), isize::MIN);
        assert_eq!(ledger.size(), usize::MAX);
        assert_eq!(ledger.total(), u128::MAX);
    }
}

// Both codecs advertise the same eight bytes. Only the primitive opts into a word.
#[derive(Default)]
struct InvoiceId(u64);
impl AbiValue for InvoiceId {
    fn descriptor() -> String {
        u64::descriptor()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        self.0.encode(out);
    }
    fn decode(input: &mut &[u8]) -> Self {
        Self(u64::decode(input))
    }
}

#[interface(id = "test.scalar-codec", version = 1)]
trait Invoices {
    fn id(&self) -> InvoiceId;
}
#[interface(id = "test.scalar-codec", version = 1)]
trait Numbers {
    fn id(&self) -> u64;
}
#[interface(id = "test.scalar-codec", version = 1)]
trait Revisions {
    fn id(&self) -> Option<u64>;
}
impl Revisions for Entry {
    fn id(&self) -> Option<u64> {
        Some(3)
    }
}
impl Invoices for Entry {
    fn id(&self) -> InvoiceId {
        InvoiceId(u64::MAX - 1)
    }
}
impl Numbers for Entry {
    fn id(&self) -> u64 {
        u64::MAX
    }
}

#[test]
fn compatible_custom_codecs_work_in_both_directions() {
    static CUSTOM: &[traitport::__private::Export] = &[InvoicesModule::export_scalar::<Entry>()];
    static PRIMITIVE: &[traitport::__private::Export] = &[NumbersModule::export_scalar::<Entry>()];
    let custom = Root::new(CUSTOM);
    let primitive = Root::new(PRIMITIVE);
    let number = NumbersScalarModule::bind(unsafe { custom.module() })
        .unwrap()
        .create();
    assert_eq!(number.id(), u64::MAX - 1);
    let invoice = InvoicesScalarModule::bind(unsafe { primitive.module() })
        .unwrap()
        .create();
    assert_eq!(invoice.id().0, u64::MAX);
    static OPTIONAL: &[traitport::__private::Export] = &[RevisionsModule::export_scalar::<Entry>()];
    let optional = Root::new(OPTIONAL);
    assert_eq!(
        RevisionsScalarModule::bind(unsafe { optional.module() })
            .unwrap()
            .create()
            .id(),
        Some(3)
    );
    assert!(RevisionsScalarModule::bind(unsafe { custom.module() }).is_err());
}
