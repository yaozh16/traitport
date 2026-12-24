//! Assemble the selected rules and apply them in order using trait objects.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

trait Rule {
    fn apply(&self, value: u64) -> u64;
}

struct First;
impl Rule for First {
    fn apply(&self, value: u64) -> u64 {
        value.rotate_left(5) ^ 1
    }
}

struct Second;
impl Rule for Second {
    fn apply(&self, value: u64) -> u64 {
        value.rotate_left(5) ^ 2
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
    // Include selection and assembly up to the first ordered result.
    let rules: Vec<Box<dyn Rule>> = ids
        .iter()
        .map(|id| -> Box<dyn Rule> {
            match id {
                1 => Box::new(First),
                2 => Box::new(Second),
                _ => unreachable!(),
            }
        })
        .collect();
    for rule in black_box(&rules) {
        value = rule.apply(value);
    }
    let value = black_box(value);
    let time = stamp.elapsed();
    Run::output(time, (0, 0), time, black_box(value));
}
