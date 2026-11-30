//! Value interfaces retain their provider and destroy each private object once.
use traitport::{interface, AbiValue};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(AbiValue, Debug, PartialEq)]
struct Data {
    text: String,
    values: Vec<Vec<String>>,
    optional: Option<Result<[i64; 2], String>>,
}
#[interface(id = "test.values", version = 1)]
trait Values {
    fn exchange(&mut self, input: Data, bytes: Vec<u8>, output: &str, pointer: &[String]) -> Data;
    fn count(&self) -> usize;
}
static DROPS: AtomicUsize = AtomicUsize::new(0);
#[derive(Default)]
struct Implementation {
    count: usize,
}
impl Values for Implementation {
    fn exchange(
        &mut self,
        mut input: Data,
        bytes: Vec<u8>,
        output: &str,
        pointer: &[String],
    ) -> Data {
        self.count += bytes.len();
        input.text.push_str(output);
        input.values.push(pointer.into());
        input
    }
    fn count(&self) -> usize {
        self.count
    }
}
impl Drop for Implementation {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn proxy_implements_trait_and_destroys_private_state_once() {
    static EXPORTS: &[traitport::__private::Export] = &[ValuesModule::export::<Implementation>()];
    let root = traitport::Root::new(EXPORTS);
    let module = ValuesModule::bind(unsafe { root.module() }).unwrap();
    let before = DROPS.load(Ordering::SeqCst);
    {
        let mut proxy = module.create();
        let values: &mut dyn Values = &mut proxy;
        let output = values.exchange(
            Data {
                text: "hello".into(),
                values: vec![],
                optional: Some(Ok([i64::MIN, i64::MAX])),
            },
            vec![0, 255],
            "\\0世界",
            &["nested".into()],
        );
        assert_eq!(output.text, "hello\\0世界");
        assert_eq!(output.values, [vec!["nested"]]);
        assert_eq!(output.optional, Some(Ok([i64::MIN, i64::MAX])));
        assert_eq!(values.count(), 2);
    }
    assert_eq!(DROPS.load(Ordering::SeqCst), before + 1);
}

#[derive(AbiValue, Debug, PartialEq)]
struct Tuple(String, Vec<u64>);
#[derive(AbiValue, Debug, PartialEq)]
struct Empty;
#[test]
fn record_shapes_and_recursive_error_values_round_trip() {
    fn round_trip<T: AbiValue + PartialEq + std::fmt::Debug>(value: T) {
        let mut bytes = Vec::new();
        value.encode(&mut bytes);
        let mut input = bytes.as_slice();
        assert_eq!(T::decode(&mut input), value);
        assert!(input.is_empty());
    }
    round_trip(Tuple("tuple".into(), vec![0, u64::MAX]));
    round_trip(Empty);
    round_trip(Data {
        text: String::new(),
        values: vec![vec![], vec!["\\0".into()]],
        optional: Some(Err("failed".into())),
    });
}

#[test]
fn borrowed_text_validates_utf8_and_leaves_the_next_argument() {
    let text = "a\0世界";
    let mut bytes = Vec::new();
    text.to_owned().encode(&mut bytes);
    42u64.encode(&mut bytes);
    let mut input = bytes.as_slice();
    let decoded = traitport::__private::decode_str(&mut input);
    assert_eq!(decoded, text);
    assert_eq!(decoded.as_ptr(), bytes[8..].as_ptr());
    assert_eq!(u64::decode(&mut input), 42);

    bytes[8] = 0xff;
    assert!(std::panic::catch_unwind(|| traitport::__private::decode_str(&mut &bytes[..])).is_err());
}

#[path = "values/scalar_returns.rs"]
mod scalar_returns;

#[path = "values/borrowed_text.rs"]
mod borrowed_text;

#[path = "values/fixed_arguments.rs"]
mod fixed_arguments;

#[path = "values/text_methods.rs"]
mod text_methods;

#[path = "values/record_slices.rs"]
mod record_slices;

#[path = "values/reply_views.rs"]
mod reply_views;

#[path = "encoding/numeric_slices.rs"]
mod numeric_slices;

#[path = "encoding/sized_sequences.rs"]
mod sized_sequences;
