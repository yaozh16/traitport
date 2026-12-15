mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
#[derive(Default)]
struct Service1;
impl Service1 {
    fn apply(&self, x: u64) -> u64 {
        x.rotate_left(5) ^ 1
    }
}
#[derive(Default)]
struct Service2;
impl Service2 {
    fn apply(&self, x: u64) -> u64 {
        x.rotate_left(5) ^ 2
    }
}
fn main() {
    let run = Run::from_args();
    assert_eq!(run.count, 1);
    let _ = &run.directory;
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
    enum Rule {
        One(Service1),
        Two(Service2),
    }
    let services = ids
        .iter()
        .map(|id| match id {
            1 => Rule::One(Service1::default()),
            2 => Rule::Two(Service2::default()),
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();
    for obj in &services {
        value = match obj {
            Rule::One(service) => service.apply(value),
            Rule::Two(service) => service.apply(value),
        };
    }
    let value = black_box(value);
    let time = stamp.elapsed();
    Run::output(time, (0, 0), time, black_box(value));
}
