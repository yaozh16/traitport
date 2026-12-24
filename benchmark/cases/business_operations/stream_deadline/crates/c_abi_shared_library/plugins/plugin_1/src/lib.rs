//! Classify the scripted event using the first or idle deadline.
#[no_mangle]
pub extern "C" fn next(first: bool, elapsed: u64, event: u64) -> u64 {
    if elapsed >= if first { 10 } else { 4 } {
        if first {
            1
        } else {
            2
        }
    } else {
        match event {
            0 => 3,
            1 => 4,
            _ => 5,
        }
    }
}
