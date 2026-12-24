//! Resolve the requested providers and include the first result in startup.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

fn main() {
    let run = Run::from_args();
    assert_eq!(run.count, 1);
    let selection = std::env::args().nth(3).unwrap_or_else(|| "1".to_owned());
    let stamp = Stamp::now();
    let ids: Vec<u8> = selection
        .split(',')
        .map(|id| id.parse().expect("numeric plugin ID"))
        .collect();
    for (index, id) in ids.iter().enumerate() {
        assert!(
            (1..=2).contains(id) && !ids[..index].contains(id),
            "invalid or duplicate selection"
        );
    }
    let mut value = black_box(17u64);

    // Bind each selected image once, keeping every library alive through the calls.
    let images: Vec<_> = ids
        .iter()
        .map(|id| {
            let path = run.directory.join(format!(
                "libbusiness_operations_assemble_single_c_abi_shared_library_plugin_{id}.so"
            ));
            unsafe { libloading::Library::new(path) }.unwrap()
        })
        .collect();
    type Apply = extern "C" fn(u64) -> u64;
    let factories: Vec<_> = images
        .iter()
        .map(|image| unsafe { image.get::<extern "C" fn() -> Apply>(b"create\0") }.unwrap())
        .collect();
    let services: Vec<_> = factories.iter().map(|create| create()).collect();
    for apply in &services {
        value = apply(value);
    }
    let value = black_box(value);
    let time = stamp.elapsed();
    Run::output(time, (0, 0), time, black_box(value));
}
