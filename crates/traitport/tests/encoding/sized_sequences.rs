//! Validate exact sizes for nested values without skipping custom codec effects.
use traitport::{__private::CallBuffer, AbiValue};
use std::cell::Cell;

#[test]
fn nested_sequences_append_to_a_reused_frame() {
    let text = vec![String::new(), String::from("雪"), String::from("abc")];
    let words = vec![vec![0x1234u16, 0x5678], vec![], vec![0xffff]];
    assert_eq!(text.reply_size(), Some(38));
    assert_eq!(text[1].reply_size(), Some(11));
    assert_eq!(words.reply_size(), Some(38));
    assert_eq!(words[0].reply_size(), Some(12));
    let mut frame = Vec::with_capacity(256);
    let storage = frame.as_ptr();
    frame.push(0xa7);
    text.encode(&mut frame);
    words.encode(&mut frame);
    frame.push(0xc1);
    assert_eq!(frame.as_ptr(), storage);
    let mut input = frame.as_slice();
    assert_eq!(u8::decode(&mut input), 0xa7);
    assert_eq!(Vec::<String>::decode(&mut input), text);
    assert_eq!(Vec::<Vec<u16>>::decode(&mut input), words);
    assert_eq!(input, [0xc1]);
    let nested = CallBuffer::new(CallBuffer::encode_bytes(&words));
    let mut input = nested.as_slice();
    assert_eq!(Vec::<Vec<u16>>::decode(&mut input), words);
    assert!(input.is_empty());
}

thread_local! {
    static WRITES: Cell<usize> = const { Cell::new(0) };
}

struct Marker;

impl AbiValue for Marker {
    const FIXED_ARGUMENT: Option<(usize, fn(&Self, &mut [u8]))> =
        Some((0, |_, _| WRITES.set(WRITES.get() + 1)));

    fn descriptor() -> String {
        "Marker".into()
    }
    fn encode(&self, _: &mut Vec<u8>) {
        WRITES.set(WRITES.get() + 1);
    }
    fn decode(_: &mut &[u8]) -> Self {
        Self
    }
}

#[test]
fn zero_width_elements_keep_their_count_and_codec_effects() {
    WRITES.set(0);
    let markers = vec![Marker, Marker, Marker];
    assert_eq!(markers.reply_size(), Some(8));
    let reply = CallBuffer::new(CallBuffer::encode_bytes(&markers));
    assert_eq!(WRITES.get(), 3);
    assert_eq!(reply.as_slice(), &3u64.to_le_bytes());
}
