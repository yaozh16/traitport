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
    // Treat both stream lengths as runtime input so the compiler cannot
    // unroll the entire retry into thirteen layout-sensitive call sites.
    let [first, retry] = std::hint::black_box([4u64, 8]);
    for j in 0..first {
        if !emit(seed + j) {
            return 0;
        }
    }
    if unsafe { visit(std::ptr::null(), 0) } == 0 {
        return 0;
    }
    for j in 0..retry {
        if !emit(seed + j + 17) {
            return 0;
        }
    }
    seed + 24
}
