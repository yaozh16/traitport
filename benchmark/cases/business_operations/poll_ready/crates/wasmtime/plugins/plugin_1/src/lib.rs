//! Model one Wasm service using host-provided socket capabilities.
#[link(wasm_import_module = "host")]
extern "C" {
    fn socket_pair() -> u32;
    fn write_byte(value: u32);
    fn read_byte(handle: u32) -> u32;
}

thread_local! {
    static READER: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

#[no_mangle]
pub extern "C" fn create() {
    READER.set(unsafe { socket_pair() });
}

#[no_mangle]
pub extern "C" fn descriptor() -> u32 {
    READER.get()
}

#[no_mangle]
pub extern "C" fn signal() {
    unsafe { write_byte(7) }
}

#[no_mangle]
pub extern "C" fn drain() -> u64 {
    u64::from(unsafe { read_byte(READER.get()) })
}
