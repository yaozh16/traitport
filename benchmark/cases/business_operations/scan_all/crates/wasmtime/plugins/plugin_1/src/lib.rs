//! Deliver the ready marker and stop as soon as the host declines another row.
#[link(wasm_import_module = "host")]
extern "C" {
    fn visit(bytes: *const u8, length: usize) -> u32;
}
#[no_mangle]
pub extern "C" fn scan(seed: u64) -> u32 {
    if unsafe { visit(std::ptr::null(), 0) } == 0 {
        return 0;
    }
    for j in 0..64 {
        let row = seed.wrapping_add(j).to_le_bytes();
        // The synchronous import borrows this row only during the callback.
        if unsafe { visit(row.as_ptr(), row.len()) } == 0 {
            return j as u32 + 1;
        }
    }
    64
}
