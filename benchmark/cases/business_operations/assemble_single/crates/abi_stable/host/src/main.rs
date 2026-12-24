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

    // Each image has its own checked module header, even when the request lists both.
    let factories: Vec<_> = ids
        .iter()
        .map(|id| {
            api::load(&run.directory.join(format!(
                "libbusiness_operations_assemble_single_abi_stable_plugin_{id}.so"
            )))
        })
        .collect();
    let services = factories.iter().map(|f| (f.create())()).collect::<Vec<_>>();
    for obj in &services {
        value = obj.apply(value);
    }
    let value = black_box(value);
    let time = stamp.elapsed();
    Run::output(time, (0, 0), time, black_box(value));
}
