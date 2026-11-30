//! Moving a callable must also move its inline state and preserve its origin destructor.
use super::{RecordBufferedMethod, RecordBufferedModule, DROPS};
use std::sync::atomic::Ordering;

pub(super) fn check_moves(inline: RecordBufferedModule<'_, 8>, heap: RecordBufferedModule<'_, 8>) {
    let before = DROPS.load(Ordering::Relaxed);
    let mut calls = Vec::new();
    for i in 0..97 {
        let module = if i % 2 == 0 { inline } else { heap };
        calls.push(RecordBufferedMethod::address(module.create(i, &[2, 3])));
    }
    let mut moved = Vec::with_capacity(calls.len());
    moved.append(&mut calls);
    moved.reverse();
    for (i, call) in moved.iter().enumerate() {
        let start = std::ptr::from_ref(call).addr();
        let range = start..start + std::mem::size_of_val(call);
        let state = call();
        assert_eq!(range.contains(&state), i % 2 == 0);
        if i % 2 == 1 {
            assert_eq!(state % 128, 0);
        }
    }
    assert_eq!(DROPS.load(Ordering::Relaxed), before);
    drop(moved);
    assert_eq!(DROPS.load(Ordering::Relaxed), before + 97);
}
