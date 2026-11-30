//! Verify scoped access to original reply bytes and host-only projections.
use traitport::__private::{CallBuffer, Export, Slice, ValueTable};
use traitport::{interface, AbiValue, AbiValueView, Root};
use std::cell::Cell;

type Label = String;
type __TraitPortViewOutput = u64;

struct Document(Vec<u8>);
impl AbiValue for Document {
    fn descriptor() -> String {
        Vec::<u8>::descriptor()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        self.0.encode(out);
    }
    fn decode(bytes: &mut &[u8]) -> Self {
        Self(Vec::decode(bytes))
    }
}
impl AbiValueView for Document {
    type View = [u8];
    fn decode_view<'a>(bytes: &mut &'a [u8]) -> &'a [u8] {
        Vec::<u8>::decode_view(bytes)
    }
}

#[interface(id = "test.host.reply", version = 1)]
trait Catalog {
    #[traitport(view = with_label)]
    fn label(&mut self, key: &str, revision: __TraitPortViewOutput) -> Label;
    #[traitport(view = with_document)]
    fn document(&self) -> Document;
    fn reads(&self) -> usize;
}

#[interface(id = "test.host.reply", version = 1)]
trait Previous {
    fn label(&mut self, key: &str, revision: u64) -> String;
    fn document(&self) -> Vec<u8>;
    fn reads(&self) -> usize;
}
#[derive(Default)]
struct Store(usize);
impl Previous for Store {
    fn label(&mut self, key: &str, revision: u64) -> String {
        self.0 += 1;
        format!("{key}/{revision}")
    }
    fn document(&self) -> Vec<u8> {
        vec![0, 0xff, self.0 as u8]
    }
    fn reads(&self) -> usize {
        self.0
    }
}

#[test]
fn an_old_export_serves_scoped_and_owned_results_from_one_object() {
    static EXPORTS: &[Export] = &[PreviousModule::export::<Store>()];
    let root = Root::new(EXPORTS);
    let mut obj = CatalogModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let outside = String::from("caller-owned");
    assert_eq!(
        obj.with_label("猫\0", 19, |s| {
            assert_eq!(s, "猫\0/19");
            &outside[..]
        }),
        "caller-owned"
    );
    assert_eq!(obj.reads(), 1);
    // A caller may re-enter a shared method while an earlier buffer is live.
    let snapshot = obj.with_document(|outer| {
        obj.with_document(|inner| {
            assert_ne!(outer.as_ptr(), inner.as_ptr());
            assert_eq!(inner, outer);
            outer.to_vec()
        })
    });
    assert_eq!(snapshot, [0, 255, 1]);
    assert_eq!(obj.label("next", 21), "next/21");
    assert_eq!(obj.document().0, [0, 255, 2]);
    let thrown = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        obj.with_label("once", 0, |_| panic!("consumer"))
    }));
    assert!(thrown.is_err());
    assert_eq!(obj.reads(), 3);
}

thread_local! { static REPLY: Cell<*const u8> = const {Cell::new(core::ptr::null())}; }

#[test]
fn the_callback_observes_the_providers_payload_in_place() {
    unsafe extern "C" fn call(_: *mut (), _: usize, _: Slice<'_, u8>) -> CallBuffer {
        let mut wire = 3u64.to_le_bytes().to_vec();
        wire.extend_from_slice(&[0, 0xff, 22, 84]);
        let reply = CallBuffer::new(wire);
        REPLY.with(|cell| cell.set(reply.as_slice()[8..].as_ptr()));
        reply
    }
    static TABLE: ValueTable = ValueTable {
        call,
        ..PreviousModule::value_table::<Store>()
    };
    static EXPORTS: &[Export] = &[unsafe {
        Export::new(
            "test.host.reply@1|traitport-values-le-v1",
            (&TABLE as *const ValueTable).cast(),
        )
    }];
    let root = Root::new(EXPORTS);
    let obj = CatalogModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    obj.with_document(|bytes| {
        assert_eq!(bytes, [0, 255, 22]);
        assert_eq!(bytes.as_ptr(), REPLY.with(Cell::get));
    });
}

#[test]
fn builtin_views_check_length_and_utf8_and_advance_the_wire_cursor() {
    let mut wire = 0u64.to_le_bytes().to_vec();
    wire.extend(3u64.to_le_bytes());
    wire.extend([0, 0xCE, 0xB2, 95]);
    let mut input = &wire[..];
    assert_eq!(Vec::<u8>::decode_view(&mut input), []);
    assert_eq!(String::decode_view(&mut input), "\0β");
    assert_eq!(input, [95]);
    let truncated = &wire[8..18];
    assert!(std::panic::catch_unwind(|| Vec::<u8>::decode_view(&mut &truncated[..])).is_err());
    wire[17] = 255;
    assert!(std::panic::catch_unwind(|| String::decode_view(&mut &wire[8..])).is_err());
}

#[path = "reply_views/payload.rs"]
mod payload;

#[path = "reply_views/string.rs"]
mod string;
