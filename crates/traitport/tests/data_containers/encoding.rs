//! Verify that stable containers retain the ordinary recursive value contract.
use traitport::{
    data::{String, Vec},
    AbiValue,
};

#[test]
fn nested_strings_share_standard_descriptors_and_canonical_bytes() {
    let ordinary = vec![
        vec![
            std::string::String::new(),
            std::string::String::from("a\0雪"),
        ],
        vec![],
        vec![std::string::String::from("🙂")],
    ];
    let values: Vec<Vec<String>> = ordinary
        .iter()
        .map(|row| {
            row.iter()
                .map(|value| String::from(value.as_str()))
                .collect()
        })
        .collect();
    assert_eq!(
        Vec::<Vec<String>>::descriptor(),
        std::vec::Vec::<std::vec::Vec<std::string::String>>::descriptor()
    );

    let mut bytes = vec![0xa5];
    values.encode(&mut bytes);
    assert_eq!(values.reply_size(), Some(bytes.len() - 1));
    0x1234u16.encode(&mut bytes);
    let mut expected = vec![0xa5];
    ordinary.encode(&mut expected);
    0x1234u16.encode(&mut expected);
    assert_eq!(bytes, expected);

    let mut input = &bytes[1..];
    let decoded = Vec::<Vec<String>>::decode(&mut input);
    assert_eq!(decoded, values);
    assert_eq!(u16::decode(&mut input), 0x1234);
    assert!(input.is_empty());
    let mut input = &bytes[1..];
    let decoded = std::vec::Vec::<std::vec::Vec<std::string::String>>::decode(&mut input);
    assert_eq!(decoded, ordinary);
    assert_eq!(u16::decode(&mut input), 0x1234);
}

#[test]
fn nested_numeric_vectors_include_empty_sequences_in_their_exact_size() {
    let values = Vec::from([Vec::from([0u64, u64::MAX, 42]), Vec::new(), Vec::from([7])]);
    let mut bytes = std::vec::Vec::new();
    values.encode(&mut bytes);
    assert_eq!(values.reply_size(), Some(bytes.len()));
    assert_eq!(bytes.len(), 8 + 3 * 8 + 4 * 8);
    let mut input = bytes.as_slice();
    assert_eq!(Vec::<Vec<u64>>::decode(&mut input), values);
    assert!(input.is_empty());
}

#[test]
fn canonical_string_decoding_rejects_invalid_utf8() {
    let mut bytes = std::vec::Vec::new();
    2u64.encode(&mut bytes);
    bytes.extend_from_slice(&[0xc0, 0xaf]);
    assert!(std::panic::catch_unwind(|| String::decode(&mut bytes.as_slice())).is_err());
}

#[derive(Debug, PartialEq)]
struct CodecOnly(u64);

impl AbiValue for CodecOnly {
    fn descriptor() -> std::string::String {
        "test:codec-only".into()
    }
    fn encode(&self, output: &mut std::vec::Vec<u8>) {
        self.0.encode(output);
    }
    fn decode(input: &mut &[u8]) -> Self {
        Self(u64::decode(input))
    }
}

#[test]
fn local_elements_without_native_contracts_remain_usable_and_encoded() {
    let values = Vec::from([CodecOnly(10), CodecOnly(20)]);
    assert!(<Vec<CodecOnly> as AbiValue>::NATIVE.is_none());
    assert!(<Vec<Vec<CodecOnly>> as AbiValue>::NATIVE.is_none());
    let mut bytes = std::vec::Vec::new();
    values.encode(&mut bytes);
    let mut input = bytes.as_slice();
    assert_eq!(Vec::<CodecOnly>::decode(&mut input), values);
    assert!(input.is_empty());
}
