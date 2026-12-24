//! Check executor identity and detect repeated names in each fresh index.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_tool_registry_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let describe =
        unsafe { image.get::<extern "C" fn(u64, u64) -> api::Spec>(b"describe\0") }.unwrap();
    let release = unsafe { image.get::<unsafe extern "C" fn(api::Spec)>(b"release\0") }.unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let mut names = std::collections::BTreeSet::new();
            let mut result = 0;
            for id in 0..32 {
                let spec = describe(black_box(id), i % 8);
                if spec.id != spec.executor {
                    // Even invalid descriptors have provider-owned names.
                    unsafe { release(spec) };
                    result = 1;
                    break;
                }
                // The provider lends UTF-8 until release. Retain an independent index key.
                let name = unsafe {
                    std::str::from_utf8_unchecked(std::slice::from_raw_parts(spec.name, spec.len))
                }
                .to_owned();
                unsafe { release(spec) };
                if !names.insert(name) {
                    result = 2;
                    break;
                }
                result += 1;
            }
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
