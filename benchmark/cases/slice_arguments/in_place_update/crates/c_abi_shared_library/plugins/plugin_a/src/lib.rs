//! Framework adapter for this implementation's in-place update workload.
mod business;
use business::Calibration;
unsafe extern "C" fn create(offset: u64) -> *mut () {
    Box::into_raw(Box::new(Calibration::new(offset))).cast()
}
unsafe extern "C" fn apply(state: *const (), values: *mut u64, length: usize) {
    // The host lends exclusive access to the slice until this entry returns.
    unsafe { &*state.cast::<Calibration>() }
        .apply(unsafe { std::slice::from_raw_parts_mut(values, length) });
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<Calibration>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    apply,
    destroy,
};
