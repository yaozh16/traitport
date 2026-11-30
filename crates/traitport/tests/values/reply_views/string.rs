//! Exercise typed string capability negotiation independently of the byte payload kind.
use traitport::__private::Export;
use traitport::{
    interface, AbiValue, AbiValueView, PayloadCodec, PayloadKind, Root, StringPayloadCodec,
};
use std::cell::Cell;

thread_local! {
    static ADDRESS: Cell<*const u8> = const { Cell::new(std::ptr::null()) };
    static TYPED: Cell<u32> = const { Cell::new(0) };
    static BYTES: Cell<u32> = const { Cell::new(0) };
}

type Label = String;
struct Raw(Vec<u8>);

impl AbiValue for Raw {
    fn descriptor() -> String {
        String::descriptor()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        self.0.encode(out)
    }
    fn decode(input: &mut &[u8]) -> Self {
        Self(Vec::decode(input))
    }
}
impl AbiValueView for Raw {
    type View = [u8];
    const PAYLOAD: Option<PayloadCodec<Self>> = Some(PayloadCodec {
        kind: PayloadKind::Utf8,
        into_bytes: |value| value.0,
        view: |bytes| bytes,
    });
    fn decode_view<'a>(input: &mut &'a [u8]) -> &'a [u8] {
        Vec::decode_view(input)
    }
}
#[interface(id = "test.string.payload", version = 1)]
trait Provider {
    #[traitport(view=read)]
    fn label(&mut self, empty: bool) -> Label;
    #[traitport(view=inspect)]
    fn raw(&self) -> Raw;
    fn calls(&self) -> u32;
}
#[derive(Default)]
struct Store(u32);
impl Provider for Store {
    fn label(&mut self, empty: bool) -> Label {
        self.0 += 1;
        let mut s = String::with_capacity(175);
        if !empty {
            s.push_str("猫\0e\u{301}🙂");
        }
        ADDRESS.set(s.as_ptr());
        s
    }
    fn raw(&self) -> Raw {
        Raw(vec![0xff])
    }
    fn calls(&self) -> u32 {
        self.0
    }
}

struct Projected(String);
impl AbiValue for Projected {
    fn descriptor() -> String {
        String::descriptor()
    }
    fn encode(&self, o: &mut Vec<u8>) {
        self.0.encode(o)
    }
    fn decode(i: &mut &[u8]) -> Self {
        Self(String::decode(i))
    }
}
impl AbiValueView for Projected {
    type View = str;
    const PAYLOAD: Option<PayloadCodec<Self>> = Some(PayloadCodec {
        kind: PayloadKind::Utf8,
        into_bytes: |v| v.0.into_bytes(),
        view: |b| {
            BYTES.set(BYTES.get() + 1);
            std::str::from_utf8(b).unwrap()
        },
    });
    const STRING_PAYLOAD: Option<StringPayloadCodec<Self>> = Some(StringPayloadCodec {
        into_string: |v| v.0,
        view: |s| {
            TYPED.set(TYPED.get() + 1);
            s
        },
    });
    fn decode_view<'a>(input: &mut &'a [u8]) -> &'a str {
        String::decode_view(input)
    }
}
#[interface(id = "test.string.payload", version = 1)]
trait Client {
    #[traitport(view=read)]
    fn label(&mut self, empty: bool) -> Projected;
    #[traitport(view=inspect)]
    fn raw(&self) -> String;
    fn calls(&self) -> u32;
}

#[test]
fn a_typed_result_preserves_storage_and_custom_projection_across_versions() {
    static NEW: &[Export] = &[ProviderModule::export_string_payloads::<Store>()];
    static OLD: &[Export] = &[ProviderModule::export_payloads::<Store>()];
    for (entries, typed) in [(NEW, true), (OLD, false)] {
        TYPED.set(0);
        BYTES.set(0);
        let root = Root::new(entries);
        let mut client = ClientPayloadModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        for empty in [false, true] {
            client.read(empty, |s| {
                assert_eq!(s.as_ptr(), ADDRESS.get());
                assert_eq!(s, if empty { "" } else { "猫\0e\u{301}🙂" });
            });
        }
        assert_eq!(client.calls(), 2);
        assert_eq!(
            (TYPED.get(), BYTES.get()),
            if typed { (2, 0) } else { (0, 2) }
        );
        assert_eq!(client.label(false).0, "猫\0e\u{301}🙂");
    }
}

#[test]
fn a_byte_codec_cannot_certify_invalid_text_through_its_utf8_kind() {
    static NEW: &[Export] = &[ProviderModule::export_string_payloads::<Store>()];
    let root = Root::new(NEW);
    let client = ClientPayloadModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let entered = Cell::new(false);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || client.inspect(|_| entered.set(true))
    ))
    .is_err());
    assert!(!entered.get());
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| client.raw())).is_err());
}

#[test]
fn a_short_string_directory_falls_back_to_the_embedded_byte_table() {
    use traitport::__private::{Slice, StringPayload, StringPayloadCall, StringPayloadTable};
    unsafe extern "C" fn unused(_: *mut (), _: usize, _: Slice<'_, u8>) -> StringPayload {
        StringPayload::new(String::from("unused"))
    }
    extern "C" fn short() -> Slice<'static, Option<StringPayloadCall>> {
        Slice::new(&[Some(unused)])
    }
    static TABLE: StringPayloadTable = StringPayloadTable {
        base: ProviderModule::__traitport_payload_table::<Store>(),
        methods: short,
    };
    static ENTRIES: &[Export] = &[unsafe {
        Export::new(
            "test.string.payload@1|traitport-values-le-v1|string-payloads@1",
            (&TABLE as *const StringPayloadTable).cast(),
        )
    }];
    let root = Root::new(ENTRIES);
    let mut o = ClientPayloadModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    TYPED.set(0);
    BYTES.set(0);
    assert_eq!(o.read(false, str::to_owned), "猫\0e\u{301}🙂");
    assert_eq!((o.calls(), TYPED.get(), BYTES.get()), (1, 0, 1));
}

#[test]
fn string_only_codecs_work_with_typed_and_canonical_views() {
    struct Title(String);
    impl AbiValue for Title {
        fn descriptor() -> String {
            String::descriptor()
        }
        fn encode(&self, out: &mut Vec<u8>) {
            self.0.encode(out)
        }
        fn decode(i: &mut &[u8]) -> Self {
            Self(String::decode(i))
        }
    }
    impl AbiValueView for Title {
        type View = str;
        const STRING_PAYLOAD: Option<StringPayloadCodec<Self>> = Some(StringPayloadCodec {
            into_string: |s| s.0,
            view: |s| {
                TYPED.set(TYPED.get() + 1);
                s
            },
        });
        fn decode_view<'a>(i: &mut &'a [u8]) -> &'a str {
            BYTES.set(BYTES.get() + 1);
            String::decode_view(i)
        }
    }
    #[interface(id = "test.only.string", version = 1)]
    trait Titles {
        #[traitport(view=read)]
        fn title(&self) -> Title;
    }
    impl Titles for Store {
        fn title(&self) -> Title {
            Title("title".into())
        }
    }
    static NEW: &[Export] = &[TitlesModule::export_string_payloads::<Store>()];
    static OLD: &[Export] = &[TitlesModule::export_payloads::<Store>()];
    for (entries, want) in [(NEW, (1, 0)), (OLD, (0, 1))] {
        TYPED.set(0);
        BYTES.set(0);
        let root = Root::new(entries);
        let o = TitlesPayloadModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        assert_eq!(o.read(str::to_owned), "title");
        assert_eq!((TYPED.get(), BYTES.get()), want);
    }
}
