//! From a fresh process select 2,1 by ID, load only selected implementations and complete the first ordered request. Exclude process creation.
mod timing;
use api::OperationDyn;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    assert_eq!(run.count, 1);
    let selection = std::env::args().nth(3).unwrap_or_else(|| "2,1".to_owned());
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
    // Load only selected libraries, and preserve the order specified by the caller.
    let factories: Vec<_> = ids
        .iter()
        .map(|id| unsafe {
            api::load(&run.directory.join(format!(
                "libbusiness_operations_assemble_pair_stabby_plugin_{id}.so"
            )))
        })
        .collect();
    let services: Vec<_> = factories.into_iter().map(|create| create()).collect();
    for service in &services {
        value = service.apply(value);
    }
    let value = black_box(value);
    let time = stamp.elapsed();
    Run::output(time, (0, 0), time, black_box(value));
}
