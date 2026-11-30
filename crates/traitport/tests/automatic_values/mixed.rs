//! Argument and result contracts choose their transports independently.
use traitport::{
    data::{String as OwnedString, Vec as OwnedVec},
    interface, AbiOwned, AbiRecord, AbiValue, Root,
};
use std::sync::atomic::{AtomicUsize, Ordering};

#[repr(C)]
#[derive(AbiOwned)]
pub struct Record {
    title: OwnedString,
}

#[interface(id = "test.automatic.native-request", version = 1)]
trait Labels {
    fn label(&self, input: &Record) -> String;
}
#[derive(Default)]
struct Labeler;
impl Labels for Labeler {
    fn label(&self, input: &Record) -> String {
        format!("{}:{}", input as *const Record as usize, input.title)
    }
}

#[test]
#[cfg(any(unix, windows))]
fn an_encoded_standard_string_result_preserves_the_native_argument_borrow() {
    static EXPORTS: &[traitport::__private::Export] = &[LabelsModule::export::<Labeler>()];
    let root = Root::new(EXPORTS);
    let object = LabelsModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let service: &dyn Labels = &object;
    let input = Record {
        title: "label\0世界".into(),
    };
    assert!(String::NATIVE.is_none());
    assert_eq!(
        service.label(&input),
        format!("{}:label\0世界", &input as *const Record as usize)
    );
}

static ENCODED: AtomicUsize = AtomicUsize::new(0);
static DECODED: AtomicUsize = AtomicUsize::new(0);
struct Request(u64);
impl AbiValue for Request {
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

#[repr(C)]
#[derive(AbiOwned)]
struct Report {
    title: OwnedString,
    values: OwnedVec<u64>,
    allocations: [usize; 2],
}
#[interface(id = "test.automatic.native-result", version = 1)]
trait Producer {
    fn build(&self, input: Request) -> Report;
}
#[derive(Default)]
struct Builder;
impl Producer for Builder {
    fn build(&self, input: Request) -> Report {
        let mut title = OwnedString::with_capacity(128);
        title.push_str("built\0世界");
        let values: OwnedVec<u64> = [input.0, u64::MAX].into();
        let allocations = [title.as_ptr() as usize, values.as_ptr() as usize];
        Report {
            title,
            values,
            allocations,
        }
    }
}

#[test]
#[cfg(any(unix, windows))]
fn an_encoded_custom_request_keeps_its_effects_and_transfers_native_result_storage() {
    static EXPORTS: &[traitport::__private::Export] = &[ProducerModule::export::<Builder>()];
    let root = Root::new(EXPORTS);
    let object = ProducerModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert!(Request::NATIVE.is_none());
    assert_eq!(ENCODED.load(Ordering::SeqCst), 0);
    assert_eq!(DECODED.load(Ordering::SeqCst), 0);
    let output = object.build(Request(29));
    assert_eq!(ENCODED.load(Ordering::SeqCst), 1);
    assert_eq!(DECODED.load(Ordering::SeqCst), 1);
    assert_eq!(output.title, "built\0世界");
    assert_eq!(output.values, [29, u64::MAX]);
    assert_eq!(
        output.allocations,
        [
            output.title.as_ptr() as usize,
            output.values.as_ptr() as usize
        ]
    );
}

mod compact {
    use super::*;
    #[repr(C)]
    #[derive(AbiOwned)]
    pub struct Output {
        pub input_address: usize,
        pub title: OwnedString,
    }
    #[interface(id = "test.automatic.result-layout", version = 1)]
    pub trait Project {
        fn project(&self, input: &Record) -> Output;
    }
    #[derive(Default)]
    pub struct Store;
    impl Project for Store {
        fn project(&self, input: &Record) -> Output {
            Output {
                input_address: input as *const Record as usize,
                title: input.title.clone(),
            }
        }
    }
}

mod aligned {
    use super::*;
    #[repr(C, align(64))]
    #[derive(AbiOwned)]
    pub struct Output {
        pub input_address: usize,
        pub title: OwnedString,
    }
    #[interface(id = "test.automatic.result-layout", version = 1)]
    pub trait Project {
        fn project(&self, input: &Record) -> Output;
    }
    #[derive(Default)]
    pub struct Store;
    impl Project for Store {
        fn project(&self, input: &Record) -> Output {
            Output {
                input_address: input as *const Record as usize,
                title: input.title.clone(),
            }
        }
    }
}

#[test]
#[cfg(any(unix, windows))]
fn a_result_layout_mismatch_falls_back_without_copying_matching_native_arguments() {
    use aligned::Project as _;
    use compact::Project as _;
    assert_eq!(compact::Output::descriptor(), aligned::Output::descriptor());
    assert_ne!(
        compact::Output::NATIVE.unwrap().descriptor(),
        aligned::Output::NATIVE.unwrap().descriptor()
    );
    static COMPACT: &[traitport::__private::Export] =
        &[compact::ProjectModule::export::<compact::Store>()];
    static ALIGNED: &[traitport::__private::Export] =
        &[aligned::ProjectModule::export::<aligned::Store>()];
    let input = Record {
        title: "layout\0世界".into(),
    };
    let original = &input as *const Record as usize;
    let root = Root::new(ALIGNED);
    let object = compact::ProjectModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let output = object.project(&input);
    assert_eq!(output.input_address, original);
    assert_eq!(output.title, input.title);

    let root = Root::new(COMPACT);
    let object = aligned::ProjectModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let output = object.project(&input);
    assert_eq!(output.input_address, original);
    assert_eq!(output.title, input.title);
}

#[repr(C, align(16))]
#[derive(Clone, Copy, AbiRecord)]
struct Row {
    id: u64,
    values: [u32; 2],
}
#[interface(id = "test.automatic.record-slice", version = 1)]
trait Rows {
    fn address(&self, input: &[Row]) -> usize;
    fn total(&self, input: &[Row]) -> u64;
}
#[derive(Default)]
struct Reader;
impl Rows for Reader {
    fn address(&self, input: &[Row]) -> usize {
        input.as_ptr() as usize
    }
    fn total(&self, input: &[Row]) -> u64 {
        input
            .iter()
            .map(|row| row.id + u64::from(row.values[0]) + u64::from(row.values[1]))
            .sum()
    }
}

#[test]
fn ordinary_record_slice_arguments_borrow_the_original_storage_without_markers() {
    static EXPORTS: &[traitport::__private::Export] = &[RowsModule::export::<Reader>()];
    let root = Root::new(EXPORTS);
    let object = RowsModule::bind(unsafe { root.module() }).unwrap().create();
    let rows = [
        Row {
            id: 7,
            values: [11, 13],
        },
        Row {
            id: 17,
            values: [19, 23],
        },
    ];
    let service: &dyn Rows = &object;
    assert!(Row::NATIVE.is_some());
    assert_eq!(service.address(&rows), rows.as_ptr() as usize);
    assert_eq!(service.total(&rows), 90);
    assert_eq!(service.address(&rows[..0]), rows.as_ptr() as usize);
    assert_eq!(service.total(&rows[..0]), 0);
}

#[repr(transparent)]
struct NativeNumber(u64);
impl AbiValue for NativeNumber {
    // This test's empty native descriptor names only the transparent u64 contract.
    const NATIVE: Option<traitport::NativeType<Self>> =
        Some(unsafe { traitport::NativeType::new(String::new) });
    fn descriptor() -> String {
        u64::descriptor()
    }
    fn encode(&self, output: &mut Vec<u8>) {
        self.0.encode(output);
    }
    fn decode(input: &mut &[u8]) -> Self {
        Self(u64::decode(input))
    }
}

static RESULT_ENCODINGS: AtomicUsize = AtomicUsize::new(0);
#[repr(transparent)]
struct EncodedNumber(u64);
impl AbiValue for EncodedNumber {
    fn descriptor() -> String {
        u64::descriptor()
    }
    fn encode(&self, output: &mut Vec<u8>) {
        RESULT_ENCODINGS.fetch_add(1, Ordering::SeqCst);
        self.0.encode(output);
    }
    fn decode(input: &mut &[u8]) -> Self {
        Self(u64::decode(input))
    }
}

#[interface(id = "test.automatic.empty-native-result", version = 1)]
trait NativeResult {
    fn number(&self) -> NativeNumber;
}
#[interface(id = "test.automatic.empty-native-result", version = 1)]
trait EncodedResult {
    fn number(&self) -> EncodedNumber;
}
#[derive(Default)]
struct NumberStore;
impl EncodedResult for NumberStore {
    fn number(&self) -> EncodedNumber {
        EncodedNumber(u64::MAX)
    }
}

#[test]
fn an_empty_native_descriptor_cannot_match_an_absent_result_capability() {
    static EXPORTS: &[traitport::__private::Export] = &[EncodedResultModule::export::<NumberStore>()];
    let root = Root::new(EXPORTS);
    let object = NativeResultModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert!(NativeNumber::NATIVE.unwrap().descriptor().is_empty());
    assert!(NativeNumber::SCALAR_RETURN.is_none());
    assert!(EncodedNumber::NATIVE.is_none());
    assert_eq!(RESULT_ENCODINGS.load(Ordering::SeqCst), 0);
    assert_eq!(object.number().0, u64::MAX);
    assert_eq!(RESULT_ENCODINGS.load(Ordering::SeqCst), 1);
}
