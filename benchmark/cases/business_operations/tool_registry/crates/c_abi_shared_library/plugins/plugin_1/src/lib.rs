//! Check executor identity and detect repeated names in each fresh index.

#[no_mangle]
pub extern "C" fn describe(id: u64, variant: u64) -> api::Spec {
    let suffix = if variant == 0 && id == 31 { 0 } else { id };
    let name = format!("tool-{suffix}").into_bytes().into_boxed_slice();
    api::Spec {
        id,
        executor: if variant == 1 && id == 31 { 0 } else { id },
        len: name.len(),
        name: Box::into_raw(name).cast(),
    }
}
/// # Safety
/// Consume an unmodified descriptor returned by this image once, after all readers exit.
#[no_mangle]
pub unsafe extern "C" fn release(spec: api::Spec) {
    unsafe {
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
            spec.name, spec.len,
        )))
    };
}
