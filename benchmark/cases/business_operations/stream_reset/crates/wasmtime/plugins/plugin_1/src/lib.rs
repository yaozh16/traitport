//! Emit an empty slice to reset the first attempt before retrying the stream.
#[link(wasm_import_module = "host")]
extern "C" {
    fn visit(bytes: *const u8, length: usize) -> u32;
}

fn emit(value: u64) -> bool {
    let bytes = value.to_le_bytes();
    // The import consumes the guest's stack bytes synchronously.
    unsafe { visit(bytes.as_ptr(), bytes.len()) != 0 }
}
#[no_mangle]
pub extern "C" fn stream(seed: u64) -> u64 {
    for j in 0..4 {
        if !emit(seed + j) {
            return 0;
        }
    }
    if unsafe { visit(std::ptr::null(), 0) } == 0 {
        return 0;
    }
    for j in 0..8 {
        if !emit(seed + j + 17) {
            return 0;
        }
    }
    seed + 24
}
