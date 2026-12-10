//! Shared dispatch preserves full signatures, method indices and codec capabilities.
use std::cell::Cell;
use traitport::{interface, Root};

type Word = u64;
#[interface(id = "test.grouped-dispatch", version = 1)]
trait Operations {
    fn first(&self, input: u64, text: &str) -> u64;
    fn narrow(&self, input: u64, text: &str) -> u32;
    fn replace(&mut self, input: u64, text: &str) -> u64;
    fn last(&self, input: u64, text: &str) -> u64;
    fn alias(&self, input: Word, text: &str) -> u64;
    fn numbers(&self, value: f64, signed: i32, flag: bool, words: &[u64]) -> u64;
}
#[derive(Default)]
struct Counter(u64);
impl Operations for Counter {
    fn first(&self, input: u64, text: &str) -> u64 {
        self.0 + input + text.len() as u64
    }
    fn narrow(&self, input: u64, text: &str) -> u32 {
        (input ^ text.len() as u64) as u32
    }
    fn replace(&mut self, input: u64, text: &str) -> u64 {
        std::mem::replace(&mut self.0, input + text.len() as u64)
    }
    fn last(&self, input: u64, text: &str) -> u64 {
        self.0 ^ input.rotate_left(7) ^ text.len() as u64
    }
    fn alias(&self, input: Word, text: &str) -> u64 {
        self.0 + input.rotate_left(3) + text.len() as u64
    }
    fn numbers(&self, value: f64, signed: i32, flag: bool, words: &[u64]) -> u64 {
        value.to_bits() ^ signed as u64 ^ u64::from(flag) ^ words.iter().sum::<u64>()
    }
}

#[test]
fn equal_signatures_share_dispatch_without_sharing_method_or_receiver_state() {
    const NATIVE: &[traitport::__private::Export] = &[OperationsModule::export::<Counter>()];
    const SCALAR: &[traitport::__private::Export] = &[OperationsModule::export_scalar::<Counter>()];
    const LEGACY: &[traitport::__private::Export] = &[OperationsModule::export_legacy::<Counter>()];
    for exports in [NATIVE, SCALAR, LEGACY] {
        let root = Root::new(exports);
        let module = OperationsModule::bind(unsafe { root.module() }).unwrap();
        let mut object = module.create();
        drop(module);
        let mut expected = Counter::default();
        for (input, text) in [(3, ""), (29, "hello"), (u32::MAX as u64, "数据")] {
            assert_eq!(object.first(input, text), expected.first(input, text));
            assert_eq!(object.narrow(input, text), expected.narrow(input, text));
            assert_eq!(object.replace(input, text), expected.replace(input, text));
            assert_eq!(object.last(input, text), expected.last(input, text));
            assert_eq!(object.alias(input, text), expected.alias(input, text));
        }
        let value = f64::from_bits(0x7ff8_0000_0000_0042);
        assert_eq!(
            object.numbers(value, -7, true, &[4, 9]),
            expected.numbers(value, -7, true, &[4, 9])
        );
        assert_eq!(
            object.numbers(-0.0, i32::MIN, false, &[]),
            expected.numbers(-0.0, i32::MIN, false, &[])
        );
    }
    #[cfg(target_has_atomic = "ptr")]
    assert_eq!(size_of::<OperationsObject>(), 2 * size_of::<usize>());
}

mod shadow {
    // A primitive spelling must not authorize truncating a different native layout.
    #[allow(non_camel_case_types)]
    #[repr(C)]
    #[derive(traitport::AbiOwned, Debug, PartialEq)]
    pub struct u64 {
        pub words: [core::primitive::u64; 2],
    }
    #[traitport::interface(id = "test.shadowed-primitive", version = 1)]
    pub trait Echo {
        fn echo(&self, value: u64) -> u64;
    }
    #[derive(Default)]
    pub struct Store;
    impl Echo for Store {
        fn echo(&self, value: u64) -> u64 {
            value
        }
    }
}

#[test]
fn shadowed_primitive_names_keep_their_complete_value() {
    use shadow::Echo;
    const EXPORTS: &[traitport::__private::Export] =
        &[shadow::EchoModule::export::<shadow::Store>()];
    let root = Root::new(EXPORTS);
    let object = shadow::EchoModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let value = shadow::u64 { words: [13, 97] };
    assert_eq!(object.echo(value), shadow::u64 { words: [13, 97] });
}

thread_local! { static DECODES: Cell<usize> = const { Cell::new(0) }; }
mod encoded_reply {
    use super::DECODES;
    pub struct Word(pub u64);
    impl traitport::AbiValue for Word {
        fn descriptor() -> String {
            <u64 as traitport::AbiValue>::descriptor()
        }
        fn encode(&self, output: &mut Vec<u8>) {
            traitport::AbiValue::encode(&self.0, output);
        }
        fn decode(input: &mut &[u8]) -> Self {
            DECODES.with(|count| count.set(count.get() + 1));
            Self(<u64 as traitport::AbiValue>::decode(input))
        }
    }
    #[traitport::interface(id = "test.reply-capability", version = 1)]
    pub trait Replies {
        fn value(&self, input: u64) -> Word;
    }
    #[derive(Default)]
    pub struct Store;
    impl Replies for Store {
        fn value(&self, input: u64) -> Word {
            Word(input + 7)
        }
    }
}
mod word_reply {
    #[traitport::interface(id = "test.reply-capability", version = 1)]
    pub trait Replies {
        fn value(&self, input: u64) -> u64;
    }
    #[derive(Default)]
    pub struct Store;
    impl Replies for Store {
        fn value(&self, input: u64) -> u64 {
            input + 7
        }
    }
}

#[test]
fn matching_codecs_with_different_reply_prototypes_use_the_encoded_entry() {
    use encoded_reply::Replies as _;
    use word_reply::Replies as _;
    const WORD: &[traitport::__private::Export] =
        &[word_reply::RepliesModule::export::<word_reply::Store>()];
    const ENCODED: &[traitport::__private::Export] =
        &[encoded_reply::RepliesModule::export::<encoded_reply::Store>()];
    for exports in [WORD, ENCODED] {
        let root = Root::new(exports);
        let before = DECODES.with(Cell::get);
        let object = encoded_reply::RepliesModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        assert_eq!(object.value(35).0, 42);
        assert_eq!(DECODES.with(Cell::get), before + 1);
        let object = word_reply::RepliesModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        assert_eq!(object.value(35), 42);
    }
}
