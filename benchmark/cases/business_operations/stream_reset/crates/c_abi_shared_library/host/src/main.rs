mod timing;
type Callback = unsafe extern "C" fn(*mut (), *const u8, usize) -> bool;
struct Service(unsafe extern "C" fn(u64, *mut (), Callback) -> u64);
impl Service {
    fn stream<F: FnMut(&[u8]) -> bool>(&self, seed: u64, visitor: &mut F) -> u64 {
        unsafe extern "C" fn accept<F: FnMut(&[u8]) -> bool>(
            context: *mut (),
            data: *const u8,
            len: usize,
        ) -> bool {
            // The provider lends each slice for one call and never retains the context.
            unsafe { (&mut *context.cast::<F>())(std::slice::from_raw_parts(data, len)) }
        }
        // The library outlives this call and the callback exclusively borrows visitor.
        unsafe { (self.0)(seed, std::ptr::from_mut(visitor).cast(), accept::<F>) }
    }
}
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Load only the trusted provider built for this signature.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_stream_reset_c_abi_shared_library_plugin_1.so"),
        )
        .unwrap()
    };
    let service = Service(unsafe { *image.get(b"run_rows\0").unwrap() });
    let loading = start.elapsed();
    let start = Stamp::now();

    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut visible = 0u64;
            let mut discarded = 0;
            let mut accept = |bytes: &[u8]| {
                if bytes.is_empty() {
                    discarded = visible;
                    visible = 0;
                } else {
                    visible =
                        visible.rotate_left(5) ^ u64::from_le_bytes(bytes.try_into().unwrap());
                }
                true
            };
            let last = service.stream(black_box(i), &mut accept);
            let result = last ^ visible ^ discarded.rotate_left(17);
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
