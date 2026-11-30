//! Exercise canonical word bytes, width negotiation and fallback on the public proxy.
use super::*;
use traitport::__private::{Export, WordRecordBinding};
use std::cell::RefCell;

thread_local! { static WRITES: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }

thread_local! { static DECODE_LENGTHS: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) }; }

struct Field<const N: usize>([u8; N]);
impl<const N: usize> AbiValue for Field<N> {
    const INDEPENDENT_ENCODING: bool = true;
    const FIXED_ARGUMENT: Option<(usize, fn(&Self, &mut [u8]))> = Some((N, |v, out| {
        WRITES.with(|trace| trace.borrow_mut().push(N as u8));
        out.copy_from_slice(&v.0);
    }));
    fn descriptor() -> String {
        <[u8; N]>::descriptor()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        WRITES.with(|trace| trace.borrow_mut().push(N as u8));
        out.extend_from_slice(&self.0);
    }
    fn decode(input: &mut &[u8]) -> Self {
        DECODE_LENGTHS.with(|trace| trace.borrow_mut().push(input.len()));
        Self(<[u8; N]>::decode(input))
    }
}

#[interface(id = "test.word-payload", version = 1)]
trait Invoice {
    fn adjust(
        &mut self,
        discount: &i16,
        #[traitport(borrow)] lines: &[u32],
        active: bool,
        factor: f32,
    ) -> Vec<u64>;
    fn trace(
        &self,
        a: Field<3>,
        tag: Field<0>,
        #[traitport(borrow)] lines: &[u32],
        b: Field<2>,
    ) -> u64;
    fn serial(&self, #[traitport(borrow)] lines: &[u32], n: u64) -> u64;
    fn rate(&mut self, #[traitport(borrow)] lines: &[u32], rate: &f32) -> Vec<u32>;
    fn priority(&self, #[traitport(borrow)] lines: &[u32], key: Field<3>) -> u64;
    fn large(&self, #[traitport(borrow)] lines: &[u32], n: u64, b: u8) -> u64;
    fn variable(&self, #[traitport(borrow)] lines: &[u32], description: String) -> String;
    fn zero(&self, #[traitport(borrow)] lines: &[u32], unit: Field<0>) -> usize;
}
impl Invoice for Counter {
    fn adjust(&mut self, discount: &i16, lines: &[u32], active: bool, factor: f32) -> Vec<u64> {
        self.0 += lines.len();
        vec![
            self.0 as u64,
            i64::from(*discount) as u64,
            u64::from(active),
            u64::from(factor.to_bits()),
        ]
    }
    fn trace(&self, a: Field<3>, _: Field<0>, _: &[u32], b: Field<2>) -> u64 {
        u64::from_le_bytes([a.0[0], a.0[1], a.0[2], b.0[0], b.0[1], 0, 0, 0])
    }
    fn serial(&self, lines: &[u32], n: u64) -> u64 {
        n ^ lines.as_ptr() as u64
    }
    fn rate(&mut self, lines: &[u32], rate: &f32) -> Vec<u32> {
        self.0 += lines.len();
        vec![self.0 as u32, rate.to_bits()]
    }
    fn priority(&self, lines: &[u32], key: Field<3>) -> u64 {
        u64::from(u32::from_le_bytes([key.0[0], key.0[1], key.0[2], 0])) + lines.len() as u64
    }
    fn large(&self, lines: &[u32], n: u64, b: u8) -> u64 {
        n ^ u64::from(b) ^ lines.as_ptr() as u64
    }
    fn variable(&self, lines: &[u32], description: String) -> String {
        format!("{} {} {}", description, lines.len(), self.0)
    }
    fn zero(&self, lines: &[u32], _: Field<0>) -> usize {
        self.0 + lines.len()
    }
}

#[test]
fn mixed_arguments_and_returns_keep_their_bits_order_and_object_state() {
    static NEW: &[Export] = &[InvoiceModule::export_word_records::<Counter>()];
    static OLD: &[Export] = &[InvoiceModule::export_single_record::<Counter>()];
    let lines = [4, 8, 13];
    let wide = 0xfd00_9988_ff0a_bc13;
    for (exports, enabled) in [(NEW, true), (OLD, false)] {
        let root = Root::new(exports);
        let module = InvoiceWordRecordModule::bind(unsafe { root.module() }).unwrap();
        let mut obj = module.create();
        for i in 0..8 {
            assert_eq!(
                WordRecordBinding::method(&obj.binding, i).is_some(),
                enabled && (2..=4).contains(&i)
            );
        }
        let nan = 0xffc0_0029;
        assert_eq!(
            obj.adjust(&-73, &lines, true, f32::from_bits(nan)),
            [3, (-73i64) as u64, 1, nan.into()]
        );
        WRITES.with(|trace| trace.borrow_mut().clear());
        DECODE_LENGTHS.with(|trace| trace.borrow_mut().clear());
        assert_eq!(
            obj.trace(Field([1, 2, 3]), Field([]), &lines, Field([4, 5])),
            0x0504030201
        );
        DECODE_LENGTHS.with(|trace| assert_eq!(*trace.borrow(), [5, 2, 2]));
        assert_eq!(obj.zero(&lines, Field([])), 6);
        WRITES.with(|trace| assert_eq!(*trace.borrow(), [3, 0, 2, 0]));
        assert_eq!(obj.rate(&[], &f32::from_bits(nan)), [3, nan]);
        DECODE_LENGTHS.with(|trace| trace.borrow_mut().clear());
        assert_eq!(obj.priority(&lines, Field([0x80, 0x9f, 0xe3])), 0xe39f83);
        DECODE_LENGTHS.with(|trace| assert_eq!(*trace.borrow(), [3]));
        assert_eq!(obj.serial(&lines, wide), wide ^ lines.as_ptr() as u64);
        assert_eq!(
            obj.large(&lines, wide, 91),
            wide ^ 91 ^ lines.as_ptr() as u64
        );
        assert_eq!(obj.variable(&lines, "€".into()), "€ 3 3");
    }
}

macro_rules! catalog {
    ($entry:ty,$key:ty) => {
        #[interface(id = "test.word-negotiation", version = 1)]
        pub(super) trait Catalog {
            fn entry(&self, #[traitport(borrow)] rows: &[$entry], key: $key) -> [usize; 2];
            fn offset(&self, #[traitport(borrow)] rows: &[$entry], offset: u8) -> usize;
        }
        impl CatalogWordRecordObject<'_> {
            pub(super) fn uses_word(&self, method: usize) -> bool {
                WordRecordBinding::method(&self.binding, method).is_some()
            }
        }
        impl Catalog for Counter {
            fn entry(&self, rows: &[$entry], key: $key) -> [usize; 2] {
                [rows.as_ptr() as usize, u16::from(key) as usize]
            }
            fn offset(&self, rows: &[$entry], offset: u8) -> usize {
                rows.len() + usize::from(offset)
            }
        }
    };
}
struct Legacy(u16);
impl From<Legacy> for u16 {
    fn from(x: Legacy) -> Self {
        x.0
    }
}
impl AbiValue for Legacy {
    const INDEPENDENT_ENCODING: bool = true;
    fn descriptor() -> String {
        u16::descriptor()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        self.0.encode(out)
    }
    fn decode(input: &mut &[u8]) -> Self {
        Legacy(u16::decode(input))
    }
}
mod modern {
    use super::*;
    catalog!(compact::Entry, u16);
}
mod legacy {
    use super::*;
    catalog!(compact::Entry, Legacy);
}
mod padded {
    use super::*;
    catalog!(aligned::Entry, u16);
}

#[test]
fn mismatched_codecs_fall_back_per_method_and_layout_mismatch_falls_back_to_values() {
    use modern::Catalog;
    static MODERN: &[Export] = &[modern::CatalogModule::export_word_records::<Counter>()];
    static LEGACY: &[Export] = &[legacy::CatalogModule::export_word_records::<Counter>()];
    static PADDED: &[Export] = &[padded::CatalogModule::export_word_records::<Counter>()];
    let rows = [compact::Entry(true, 7)];
    for (exports, fixed, borrowed) in [
        (MODERN, true, true),
        (LEGACY, false, true),
        (PADDED, false, false),
    ] {
        let root = Root::new(exports);
        let module = unsafe { root.module() };
        let obj = modern::CatalogWordRecordModule::bind(module)
            .unwrap()
            .create();
        assert_eq!(obj.uses_word(0), fixed);
        assert_eq!(obj.uses_word(1), borrowed);
        let [address, value] = obj.entry(&rows, 61234);
        assert_eq!(address == rows.as_ptr() as usize, borrowed);
        assert_eq!(value, 61234);
        assert_eq!(obj.offset(&rows, 4), 5);
        let aligned = padded::CatalogWordRecordModule::bind(module)
            .unwrap()
            .create();
        assert_eq!(aligned.uses_word(0), !borrowed);
        assert_eq!(
            padded::Catalog::offset(&aligned, &[aligned::Entry(true, 4)], 6),
            7
        );
        let older = legacy::CatalogWordRecordModule::bind(module)
            .unwrap()
            .create();
        assert!(!older.uses_word(0));
        assert_eq!(legacy::Catalog::entry(&older, &rows, Legacy(51))[1], 51);
    }
}

#[test]
fn advertised_widths_are_checked_before_using_the_word_callback() {
    use traitport::__private::{
        CallBuffer, RecordView, ScalarTable, Slice, WordRecordCalls, WordRecordTable,
    };
    // The extra root advertises a different width for priority and an identical
    // width for serial. Its scalar callback identifies when it was selected.
    extern "C" fn widths() -> Slice<'static, u8> {
        Slice::new(&[0, 0, 8, 0, 6, 0, 0, 0])
    }
    unsafe extern "C" fn buffered(_: *mut (), _: usize, _: u64, _: RecordView<'_>) -> CallBuffer {
        CallBuffer::new(31415u64.to_le_bytes().to_vec())
    }
    unsafe extern "C" fn scalar(_: *mut (), _: usize, _: u64, _: RecordView<'_>) -> u64 {
        31415
    }
    static TABLE: WordRecordTable<ScalarTable> = WordRecordTable {
        base: InvoiceModule::single_record_table::<Counter>(),
        widths,
        calls: WordRecordCalls {
            call: buffered,
            call_scalar: scalar,
        },
    };
    static EXPORTS: &[Export] = &[unsafe {
        Export::new("test.word-payload@1|traitport-values-le-v1|record-slices@1|Scalar|single-view@1|word-requests@1", (&TABLE as *const WordRecordTable<ScalarTable>).cast())
    }];
    let root = Root::new(EXPORTS);
    let obj = InvoiceWordRecordModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert_eq!(obj.priority(&[], Field([9, 8, 7])), 0x070809);
    assert_eq!(obj.serial(&[], 13), 31415);
}

#[test]
fn a_view_only_interface_binds_and_uses_its_existing_transport() {
    static EXPORTS: &[Export] = &[compact::AddressModule::export_word_records::<Counter>()];
    let root = Root::new(EXPORTS);
    let module = unsafe { root.module() };
    let rows = [compact::Entry(true, 5)];
    let obj = compact::AddressWordRecordModule::bind(module)
        .unwrap()
        .create();
    assert_eq!(
        compact::Address::address(&obj, &rows),
        [rows.as_ptr() as usize, 5]
    );
    let padded = aligned::AddressWordRecordModule::bind(module)
        .unwrap()
        .create();
    let rows = [aligned::Entry(true, 6)];
    let [pointer, value] = aligned::Address::address(&padded, &rows);
    assert_ne!(pointer, rows.as_ptr() as usize);
    assert_eq!(value, 6);
    assert!(ChangedWordRecordModule::bind(module).is_err());
}
