//! Exercise inline ownership, UTF-8 transitions and heap allocation moves.
use traitport::data::{String, Vec};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn short_text_moves_with_its_owner_and_clones_independently() {
    let text = Box::new(String::from("tag\0雪"));
    let start = &*text as *const String as usize;
    assert!((start..start + size_of::<String>()).contains(&(text.as_ptr() as usize)));
    let mut copied = text.clone();
    copied.as_mut_str().make_ascii_uppercase();
    let moved = std::thread::spawn(move || {
        let mut text = *text;
        text.push('🙂');
        text
    })
    .join()
    .unwrap();
    assert_eq!(moved, "tag\0雪🙂");
    assert_eq!(*copied, "TAG\0雪");
}

#[test]
fn unicode_crosses_the_inline_boundary_then_keeps_reserved_heap_storage() {
    let capacity = String::new().capacity();
    let prefix = "a".repeat(capacity - 1);
    let mut text = String::from(prefix.as_str());
    assert_eq!(text.capacity(), capacity);
    text.push('雪');
    assert_eq!(text.to_std(), format!("{prefix}雪"));
    assert!(text.capacity() >= capacity + 2);
    let pointer = text.as_ptr();
    let allocated = text.capacity();
    assert_eq!(text.pop(), Some('雪'));
    assert_eq!(text, prefix);
    text.clear();
    assert!(text.is_empty());
    text.push_str("🙂");
    assert_eq!(text.as_ptr(), pointer);
    assert_eq!(text.capacity(), allocated);
    text.reserve(allocated * 2);
    assert_eq!(text, "🙂");
    assert!(text.capacity() >= 4 + allocated * 2);
}

#[test]
fn byte_conversions_preserve_heap_ownership_even_for_empty_and_short_text() {
    for content in ["", "short", "an owned string longer than two machine words"] {
        let mut bytes = Vec::with_capacity(128);
        bytes.extend_from_slice(content.as_bytes());
        let pointer = bytes.as_ptr();
        let text = String::from_utf8(bytes).unwrap();
        assert_eq!(text.as_ptr(), pointer);
        assert_eq!(text.capacity(), 128);
        assert_eq!(text, content);
        let bytes = text.into_bytes();
        assert_eq!(bytes.as_ptr(), pointer);
        assert_eq!(bytes.capacity(), 128);
        assert_eq!(&*bytes, content.as_bytes());
    }
    let bytes = String::from("inline雪").into_bytes();
    assert_eq!(&*bytes, "inline雪".as_bytes());
    assert!(String::from_utf8(Vec::new())
        .unwrap()
        .into_bytes()
        .is_empty());
}

#[test]
fn failed_growth_preserves_inline_and_heap_text() {
    for mut text in [String::from("small"), String::with_capacity(128)] {
        text.push('雪');
        let original = text.to_std();
        let pointer = text.as_ptr();
        let capacity = text.capacity();
        assert!(catch_unwind(AssertUnwindSafe(|| text.reserve(usize::MAX))).is_err());
        assert_eq!(text, original);
        assert_eq!(text.as_ptr(), pointer);
        assert_eq!(text.capacity(), capacity);
    }
}

#[test]
fn appends_cross_storage_boundaries_with_runtime_lengths() {
    let long = "雪🙂\0".repeat(129);
    let chunks = ["", "a", "é", "abcdefghijklmnop", long.as_str(), "tail"];
    // Empty heap storage can have less capacity than the inline buffer. Also
    // exercise full inline storage and a short string with reserved heap space.
    for mut actual in [
        String::new(),
        String::from_utf8(Vec::new()).unwrap(),
        String::from_utf8(Vec::with_capacity(1)).unwrap(),
        String::from("abcdefghijklmnop"),
        String::with_capacity(128),
    ] {
        let mut expected = actual.to_std();
        for chunk in chunks {
            actual.push_str(std::hint::black_box(chunk));
            expected.push_str(chunk);
            assert_eq!(actual, expected);
            assert!(actual.capacity() >= actual.len());
        }
        actual.clear();
        actual.push_str("reused雪");
        assert_eq!(actual, "reused雪");
    }
}

#[test]
fn mutations_match_standard_strings_across_repeated_storage_transitions() {
    for initial_length in 0..=64 {
        let initial = "x".repeat(initial_length);
        let mut actual = String::from(initial.as_str());
        let mut expected = initial;
        for step in 0..100 {
            match step % 7 {
                0 => {
                    actual.push('雪');
                    expected.push('雪');
                }
                1 => {
                    actual.push_str("\0abc🙂");
                    expected.push_str("\0abc🙂");
                }
                2 => assert_eq!(actual.pop(), expected.pop()),
                3 => {
                    actual.reserve(step);
                    expected.reserve(step);
                }
                4 => {
                    actual.as_mut_str().make_ascii_uppercase();
                    expected.make_ascii_uppercase();
                }
                5 => actual = actual.clone(),
                _ => {
                    actual.clear();
                    expected.clear();
                }
            }
            assert_eq!(actual, expected);
        }
    }
}
