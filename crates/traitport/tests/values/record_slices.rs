//! Exercise native borrows, canonical fallback and layout negotiation at the public binding.
use traitport::{interface, AbiRecord, AbiValue, Root};

#[path = "single_record_view.rs"]
mod single_record_view;
#[path = "word_record_requests.rs"]
mod word_record_requests;

type Samples = [i16; 2];
#[repr(C)]
#[derive(Clone, Copy, AbiRecord)]
struct Pair(Samples, bool);

#[repr(C, align(32))]
#[derive(Clone, Copy, AbiRecord)]
struct Row {
    id: u8,
    pair: Pair,
}

#[interface(id = "test.native-records", version = 1)]
trait Reader {
    fn read(
        &mut self,
        #[traitport(borrow)] rows: &[Row],
        separator: &str,
        #[traitport(borrow)] flags: &[bool],
    ) -> Vec<usize>;
    fn count(&self) -> usize;
    fn empty(&self, #[traitport(borrow)] z: &[()]) -> usize;
    fn text_address(&self, label: &str) -> usize;
}
#[derive(Default)]
struct Counter(usize);
impl Reader for Counter {
    fn read(&mut self, rows: &[Row], separator: &str, flags: &[bool]) -> Vec<usize> {
        self.0 += 1;
        let total: i32 = rows
            .iter()
            .filter(|r| r.pair.1)
            .map(|r| i32::from(r.id) + i32::from(r.pair.0[0]))
            .sum();
        vec![
            rows.as_ptr() as usize,
            flags.as_ptr() as usize,
            total as usize,
            flags.iter().filter(|f| **f).count(),
            separator.as_ptr() as usize,
        ]
    }
    fn count(&self) -> usize {
        self.0
    }
    fn empty(&self, z: &[()]) -> usize {
        z.len()
    }
    fn text_address(&self, label: &str) -> usize {
        label.as_ptr() as usize
    }
}

#[test]
fn views_preserve_addresses_and_state_for_nested_records_and_subslices() {
    static EXPORTS: &[traitport::__private::Export] = &[ReaderModule::export_records::<Counter>()];
    let root = Root::new(EXPORTS);
    let mut reader = ReaderRecordModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let rows = [Row {
        id: 3,
        pair: Pair([7, -4], true),
    }; 4];
    let flags = [false, true, true, false];
    let label = String::from("读");
    for (rows, flags) in [(&rows[1..], &flags[..2]), (&rows[2..2], &flags[3..3])] {
        assert_eq!(
            reader.read(rows, &label, flags),
            [
                rows.as_ptr() as usize,
                flags.as_ptr() as usize,
                10 * rows.len(),
                usize::from(!flags.is_empty()),
                label.as_ptr() as usize
            ]
        );
    }
    assert_eq!(reader.count(), 2);
    assert_eq!(reader.text_address(&label), label.as_ptr() as usize);
    assert_eq!(reader.empty(&[(); 123]), 123);
}

macro_rules! reader {
    ($($repr:meta),+) => {
        #[repr($($repr),+)]
        #[derive(Clone, Copy, traitport::AbiRecord)]
        pub struct Entry(pub bool, pub u32);
        #[traitport::interface(id = "test.record-layout", version = 1)]
        pub trait Address {
            fn address(&self, #[traitport(borrow)] entries: &[Entry]) -> [usize; 2];
        }
        impl Address for super::Counter {
            fn address(&self, entries: &[Entry]) -> [usize; 2] {
                [entries.as_ptr() as usize, entries.iter().filter(|e| e.0).map(|e| e.1 as usize).sum()]
            }
        }
    };
}
mod compact {
    reader!(C);
}
mod aligned {
    reader!(C, align(64));
}

#[interface(id = "test.record-layout", version = 1)]
trait Changed {
    fn address(&self, #[traitport(borrow)] entries: &[compact::Entry]) -> u32;
}
impl Changed for Counter {
    fn address(&self, entries: &[compact::Entry]) -> u32 {
        entries[0].1
    }
}

#[test]
fn changing_a_method_result_rejects_the_interface_before_creation() {
    static EXPORTS: &[traitport::__private::Export] =
        &[compact::AddressModule::export_records::<Counter>()];
    let root = Root::new(EXPORTS);
    assert!(ChangedRecordModule::bind(unsafe { root.module() }).is_err());
    static UPDATED: &[traitport::__private::Export] = &[ChangedModule::export_records::<Counter>()];
    let root = Root::new(UPDATED);
    let module = unsafe { root.module() };
    assert!(compact::AddressRecordModule::bind(module).is_err());
    assert_eq!(
        ChangedRecordModule::bind(module)
            .unwrap()
            .create()
            .address(&[compact::Entry(true, 17)]),
        17
    );
}

#[test]
fn different_stride_and_older_tables_use_the_canonical_codec() {
    use compact::Address;
    static MATCHED: &[traitport::__private::Export] =
        &[compact::AddressModule::export_records::<Counter>()];
    static PADDED: &[traitport::__private::Export] =
        &[aligned::AddressModule::export_records::<Counter>()];
    static SCALAR: &[traitport::__private::Export] =
        &[aligned::AddressModule::export_scalar::<Counter>()];
    static OLDER: &[traitport::__private::Export] = &[aligned::AddressModule::export::<Counter>()];
    let entries = [
        compact::Entry(false, 999),
        compact::Entry(true, 31),
        compact::Entry(true, 7),
    ];
    for (exports, shared) in [
        (MATCHED, true),
        (PADDED, false),
        (SCALAR, false),
        (OLDER, false),
    ] {
        let root = Root::new(exports);
        let reader = compact::AddressRecordModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        let [pointer, sum] = reader.address(&entries);
        assert_eq!(sum, 38);
        assert_eq!(pointer == entries.as_ptr() as usize, shared);
    }
    let root = Root::new(MATCHED);
    let reader = aligned::AddressRecordModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let aligned = [aligned::Entry(true, 11); 3];
    let [pointer, sum] = aligned::Address::address(&reader, &aligned);
    assert_ne!(pointer, aligned.as_ptr() as usize);
    assert_eq!(sum, 33);
}

struct Framed(u64);
impl AbiValue for Framed {
    fn descriptor() -> String {
        u64::descriptor()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        assert_eq!(out.len(), 12);
        self.0.encode(out);
    }
    fn decode(input: &mut &[u8]) -> Self {
        assert_eq!(input.len(), 18);
        Self(u64::decode(input))
    }
}
macro_rules! framed_reader {
    ($interface:ident, $arg:ty, $extract:expr) => {
        #[interface(id = "test.record-frame", version = 1)]
        trait $interface {
            fn inspect(
                &self,
                #[traitport(borrow)] prefix: &[u32],
                count: $arg,
                #[traitport(borrow)] tail: &[u16],
            ) -> usize;
        }
        impl $interface for Counter {
            fn inspect(&self, prefix: &[u32], count: $arg, tail: &[u16]) -> usize {
                prefix[0] as usize + ($extract)(count) as usize + usize::from(tail[0])
            }
        }
    };
}
framed_reader!(Plain, u64, |n| n);
framed_reader!(Context, Framed, |n: Framed| n.0);

#[test]
fn a_frame_dependent_codec_on_either_side_preserves_the_whole_request() {
    static PLAIN: &[traitport::__private::Export] = &[PlainModule::export_records::<Counter>()];
    static CONTEXT: &[traitport::__private::Export] = &[ContextModule::export_records::<Counter>()];
    for exports in [PLAIN, CONTEXT] {
        let root = Root::new(exports);
        let module = unsafe { root.module() };
        assert_eq!(
            PlainRecordModule::bind(module)
                .unwrap()
                .create()
                .inspect(&[7], 2, &[9]),
            18
        );
        assert_eq!(
            ContextRecordModule::bind(module)
                .unwrap()
                .create()
                .inspect(&[7], Framed(2), &[9]),
            18
        );
    }
}
