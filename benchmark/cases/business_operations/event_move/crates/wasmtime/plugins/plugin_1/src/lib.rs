//! Take ownership of a host-filled guest payload for each event.
#[no_mangle]
pub extern "C" fn allocate(length: usize) -> *mut u8 {
    Box::into_raw(Box::<[u8]>::new_uninit_slice(length)).cast()
}

#[no_mangle]
pub unsafe extern "C" fn append(id: u64, input: *mut u8, len: usize, reply: *mut u8) -> u32 {
    // The host initializes all bytes before handing off this allocation.
    let bytes = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(input, len)) };
    let output = reply.cast::<[u8; 8]>();
    if id % 8 == 0 {
        unsafe { output.write(id.to_le_bytes()) };
        return 0;
    }
    let sum = bytes.iter().fold(id, |sum, &x| sum.wrapping_add(x as u64));
    unsafe { output.write(sum.to_le_bytes()) };
    1
}

#[no_mangle]
pub unsafe extern "C" fn release(reply: *mut u8) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(reply, 8)) });
}
