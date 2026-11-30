//! Exercise stable containers as ordinary local owning data.
use traitport::data::{String, Vec};
use std::{
    mem::{align_of, size_of},
    panic::{catch_unwind, AssertUnwindSafe},
};

#[path = "data_containers/encoding.rs"]
mod encoding;
#[path = "data_containers/ownership.rs"]
mod ownership;
#[path = "data_containers/strings.rs"]
mod strings;

#[test]
fn empty_containers_have_valid_views_and_stable_headers() {
    let values = Vec::<u64>::new();
    assert!(values.is_empty());
    assert_eq!(values.capacity(), 0);
    assert_eq!(values.as_slice(), []);
    assert_eq!(values.as_ptr() as usize % align_of::<u64>(), 0);
    assert_eq!(Vec::<u64>::with_capacity(0), values);
    assert_eq!(Vec::<u64>::default(), values);
    assert_eq!(size_of::<Vec<u64>>(), 3 * size_of::<usize>());
    assert_eq!(size_of::<String>(), size_of::<Vec<u8>>());
    let mut text = String::default();
    assert_eq!(text, "");
    assert_eq!(text.pop(), None);
    text.clear();
    assert!(text.as_bytes().is_empty());
}

#[test]
fn clone_move_mutation_and_standard_conversions_preserve_values() {
    let mut original: Vec<_> = [10, 20, 30].into_iter().collect();
    let mut copied = original.clone();
    copied[1] = 99;
    copied.extend_from_slice(&[40, 50]);
    assert_eq!(original, [10, 20, 30]);
    assert_eq!(copied, [10, 99, 30, 40, 50]);
    assert_ne!(original.as_ptr(), copied.as_ptr());

    for value in &mut original {
        *value += 1;
    }
    assert_eq!((&original).into_iter().sum::<i32>(), 63);
    let pointer = original.as_ptr();
    let mut moved = original;
    assert_eq!(moved.as_ptr(), pointer);
    assert_eq!(moved.pop(), Some(31));
    assert_eq!(moved.to_std(), vec![11, 21]);
    assert_eq!(moved.into_std(), vec![11, 21]);

    let mut from_standard = Vec::from(vec![String::from("left"), String::from("right")]);
    from_standard.truncate(1);
    assert_eq!(from_standard[0], "left");
    from_standard.clear();
    assert!(from_standard.is_empty());
    from_standard.push("again".into());
    assert_eq!(from_standard, ["again"]);
}

#[test]
fn growth_and_cloning_preserve_large_element_alignment() {
    #[derive(Clone, Debug, PartialEq)]
    #[repr(align(8192))]
    struct Aligned(u64);

    let mut values = Vec::with_capacity(1);
    for index in 0..19 {
        values.push(Aligned(index));
        assert_eq!(values.as_ptr() as usize % align_of::<Aligned>(), 0);
        assert_eq!(values[index as usize].0, index);
    }
    values.reserve(37);
    assert_eq!(values.as_ptr() as usize % align_of::<Aligned>(), 0);
    assert!(values.capacity() >= values.len() + 37);
    let copied = values.clone();
    assert_eq!(copied.as_ptr() as usize % align_of::<Aligned>(), 0);
    assert_eq!(copied, values);
    assert_eq!(values.into_iter().map(|value| value.0).sum::<u64>(), 171);
}

#[test]
fn overflowing_capacity_panics_before_requesting_storage() {
    assert!(catch_unwind(|| Vec::<u64>::with_capacity(usize::MAX)).is_err());
    assert!(catch_unwind(|| Vec::<[u8; 2]>::with_capacity(isize::MAX as usize)).is_err());

    let mut values = Vec::from([42u64]);
    let pointer = values.as_ptr();
    let capacity = values.capacity();
    assert!(catch_unwind(AssertUnwindSafe(|| values.reserve(usize::MAX))).is_err());
    assert_eq!(values, [42]);
    assert_eq!(values.as_ptr(), pointer);
    assert_eq!(values.capacity(), capacity);

    let mut zero_sized = Vec::with_capacity(usize::MAX);
    zero_sized.push(());
    assert!(catch_unwind(AssertUnwindSafe(|| zero_sized.reserve(usize::MAX))).is_err());
    assert_eq!(zero_sized.len(), 1);
    assert_eq!(zero_sized.pop(), Some(()));
}

#[test]
fn strings_keep_utf8_through_unicode_mutation_and_conversion() {
    let mut text = String::from("a\0雪🙂");
    assert_eq!(text.as_bytes(), "a\0雪🙂".as_bytes());
    assert_eq!(text.pop(), Some('🙂'));
    assert_eq!(text.pop(), Some('雪'));
    text.push('界');
    text.push_str("/é");
    text.as_mut_str().make_ascii_uppercase();
    assert_eq!(text, "A\0界/é");

    let mut copied = text.clone();
    copied.push('!');
    assert_eq!(text.to_std(), "A\0界/é");
    assert_eq!(format!("{copied}"), "A\0界/é!");
    assert_eq!(format!("{copied:?}"), format!("{:?}", copied.as_str()));
    let standard = std::string::String::from("converted雪");
    assert_eq!(String::from(standard.clone()).to_std(), standard);
    assert_eq!(String::from(&standard).as_str(), standard.as_str());

    let mut collected: String = ['雪', '\0', '🙂'].into_iter().collect();
    collected.extend(['é', '!']);
    assert_eq!(collected, "雪\0🙂é!");
    let bytes = collected.into_bytes();
    assert_eq!(String::from_utf8(bytes).unwrap(), "雪\0🙂é!");
    assert!(String::from_utf8(Vec::from([0xff, 0x80])).is_err());
    assert!(String::from_utf8(Vec::from([0xe9, 0x9b])).is_err());
    assert!(String::from_utf8(Vec::new()).unwrap().is_empty());
}
