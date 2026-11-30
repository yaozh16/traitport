//! Check negotiated payload ownership, per-method fallback and receiver identity.
use super::Document;
use traitport::__private::{Export, PayloadBuffer, PayloadTable, Slice};
use traitport::{interface, AbiValue, AbiValueView, PayloadCodec, PayloadKind, Root};
use std::cell::Cell;

thread_local! {
    static SOURCE: Cell<*const u8> = const { Cell::new(std::ptr::null()) };
    static DECODED: Cell<usize> = const { Cell::new(0) };
}

#[interface(id = "test.payload", version = 1)]
trait Provider {
    #[traitport(view = with_blob)]
    fn blob(&mut self, len: u32) -> Vec<u8>;
    #[traitport(view = with_bytes)]
    fn bytes(&self) -> Vec<u8>;
    fn plain(&self) -> String;
    fn calls(&self) -> u32;
}
#[derive(Default)]
struct Store(u32);
impl Provider for Store {
    fn blob(&mut self, len: u32) -> Vec<u8> {
        self.0 += 1;
        let mut data = Vec::with_capacity(len as usize + 37);
        data.resize(len as usize, self.0 as u8);
        SOURCE.set(data.as_ptr());
        data
    }
    fn bytes(&self) -> Vec<u8> {
        b"data".to_vec()
    }
    fn plain(&self) -> String {
        "雪".into()
    }
    fn calls(&self) -> u32 {
        self.0
    }
}

struct Text(String);
impl AbiValue for Text {
    fn descriptor() -> String {
        Vec::<u8>::descriptor()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        self.0.encode(out);
    }
    fn decode(input: &mut &[u8]) -> Self {
        Self(String::decode(input))
    }
}
impl AbiValueView for Text {
    type View = str;
    const PAYLOAD: Option<PayloadCodec<Self>> = Some(PayloadCodec {
        kind: PayloadKind::Utf8,
        into_bytes: |x| x.0.into_bytes(),
        view: |b| std::str::from_utf8(b).unwrap(),
    });
    fn decode_view<'a>(input: &mut &'a [u8]) -> &'a str {
        DECODED.set(DECODED.get() + 1);
        String::decode_view(input)
    }
}
#[interface(id = "test.payload", version = 1)]
trait Client {
    #[traitport(view = inspect)]
    fn blob(&mut self, len: u32) -> Vec<u8>;
    #[traitport(view = text)]
    fn bytes(&self) -> Text;
    #[traitport(view = label)]
    fn plain(&self) -> String;
    fn calls(&self) -> u32;
}

#[test]
fn original_allocation_and_fallbacks_share_one_receiver() {
    static ENTRIES: &[Export] = &[ProviderModule::export_payloads::<Store>()];
    let root = Root::new(ENTRIES);
    let mut client = ClientPayloadModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    for n in [0, 7, 512] {
        client.inspect(n, |view| {
            assert_eq!(view.as_ptr(), SOURCE.get());
            assert_eq!(view.len(), n as usize);
        });
    }
    DECODED.set(0);
    assert_eq!(client.text(str::to_owned), "data");
    assert_eq!(DECODED.get(), 1);
    assert_eq!(client.label(str::to_owned), "雪");
    assert_eq!(client.blob(1), [4]);
    assert_eq!(client.calls(), 4);
    assert_eq!(client.bytes().0, "data");
    assert_eq!(client.plain(), "雪");
}

#[test]
fn a_host_codec_without_payload_support_decodes_the_canonical_view() {
    #[interface(id = "test.payload", version = 1)]
    trait Other {
        #[traitport(view = inspect)]
        fn blob(&mut self, len: u32) -> Document;
        fn bytes(&self) -> Vec<u8>;
        fn plain(&self) -> String;
        fn calls(&self) -> u32;
    }
    static ENTRIES: &[Export] = &[ProviderModule::export_payloads::<Store>()];
    let root = Root::new(ENTRIES);
    let mut client = OtherPayloadModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert_eq!(client.inspect(3, |v| v.to_vec()), [1; 3]);
    assert_eq!(client.calls(), 1);
    assert_eq!(client.blob(2).0, [2; 2]);
    assert_eq!(client.bytes(), b"data");
    assert_eq!(client.plain(), "雪");
}

#[test]
fn incomplete_kind_directory_uses_the_embedded_canonical_table() {
    extern "C" fn kinds() -> Slice<'static, u8> {
        Slice::new(&[1])
    }
    unsafe extern "C" fn unused(_: *mut (), _: usize, _: Slice<'_, u8>) -> PayloadBuffer {
        unreachable!("method directory is incomplete")
    }
    static TABLE: PayloadTable = PayloadTable {
        base: ProviderModule::value_table::<Store>(),
        kinds,
        call: unused,
    };
    static ENTRIES: &[Export] = &[unsafe {
        Export::new(
            "test.payload@1|traitport-values-le-v1|byte-payloads@1",
            (&TABLE as *const PayloadTable).cast(),
        )
    }];
    let root = Root::new(ENTRIES);
    let mut client = ClientPayloadModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    assert_eq!(client.inspect(7, <[u8]>::to_vec), [1; 7]);
}

#[test]
fn invalid_utf8_is_rejected_before_the_callback() {
    extern "C" fn kinds() -> Slice<'static, u8> {
        Slice::new(&[0, 0, 2, 0])
    }
    unsafe extern "C" fn invalid(_: *mut (), _: usize, _: Slice<'_, u8>) -> PayloadBuffer {
        PayloadBuffer::new(vec![0xff])
    }
    static TABLE: PayloadTable = PayloadTable {
        base: ProviderModule::value_table::<Store>(),
        kinds,
        call: invalid,
    };
    static ENTRIES: &[Export] = &[unsafe {
        Export::new(
            "test.payload@1|traitport-values-le-v1|byte-payloads@1",
            (&TABLE as *const PayloadTable).cast(),
        )
    }];
    let root = Root::new(ENTRIES);
    let client = ClientPayloadModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let entered = Cell::new(false);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.label(|_| entered.set(true));
    }));
    assert!(result.is_err());
    assert!(!entered.get());
}
