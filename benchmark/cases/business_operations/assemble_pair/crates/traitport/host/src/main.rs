mod timing;
use api::*;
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
    let images: std::vec::Vec<_> = ids
        .iter()
        .map(|id| unsafe {
            traitport::Library::open(run.directory.join(format!(
                "libbusiness_operations_assemble_pair_traitport_plugin_{}.so",
                id
            )))
            .unwrap()
        })
        .collect();
    let factories: std::vec::Vec<_> = images
        .iter()
        .map(|image| OperationModule::bind(image.module()).unwrap())
        .collect();
    let services = factories.iter().map(|f| f.create()).collect::<Vec<_>>();
    for obj in &services {
        value = obj.apply(value);
    }
    let value = black_box(value);
    let time = stamp.elapsed();
    Run::output(time, (0, 0), time, black_box(value));
}
