//! Exercise group retirement, persistent objects and exact ownership using tracked handles.
#[allow(dead_code)]
#[path = "../src/constants.rs"]
mod constants;
#[path = "../src/workload.rs"]
mod workload;
use std::{cell::RefCell, collections::BTreeMap};
use workload::Objects;

#[derive(Debug, PartialEq)]
enum Event {
    Create(u64),
    Call(u64, u64),
    Destroy(u64),
}
#[derive(Default)]
struct Provider {
    alive: BTreeMap<usize, u64>,
    events: Vec<Event>,
}
impl Provider {
    fn create(&mut self, seed: u64) -> *mut () {
        let handle = Box::into_raw(Box::new(seed));
        assert!(self.alive.insert(handle as usize, seed).is_none());
        self.events.push(Event::Create(seed));
        handle.cast()
    }
    fn call(&mut self, handle: *const (), input: u64) -> u64 {
        let seed = self.alive[&(handle as usize)];
        self.events.push(Event::Call(seed, input));
        seed.wrapping_add(input)
    }
    fn destroy(&mut self, handle: *mut ()) {
        let seed = self
            .alive
            .remove(&(handle as usize))
            .expect("release a live object once");
        self.events.push(Event::Destroy(seed));
        unsafe {
            drop(Box::from_raw(handle.cast::<u64>()));
        }
    }
}
thread_local! {
    static PROVIDER: RefCell<Provider> = RefCell::new(Provider::default());
}
unsafe extern "C" fn create(seed: u64) -> *mut () {
    PROVIDER.with_borrow_mut(|provider| provider.create(seed))
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    PROVIDER.with_borrow_mut(|provider| provider.call(state, input))
}
unsafe extern "C" fn destroy(state: *mut ()) {
    PROVIDER.with_borrow_mut(|provider| provider.destroy(state));
}
static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};

#[test]
fn groups_retire_before_replacement_and_all_handles_are_released() {
    for n in [1, 7, 32, 64] {
        PROVIDER.with_borrow_mut(|provider| *provider = Provider::default());
        let mut objects = Objects::new(&FACTORY, n);
        let mut short: Vec<_> = (8 * n..16 * n).map(|x| x as u64).collect();
        PROVIDER.with_borrow_mut(|provider| {
            assert_eq!(provider.alive.len(), 16 * n);
            provider.events.clear();
        });
        let checksum = objects.execute(&FACTORY, 9);
        let mut expected = Vec::new();
        let mut sum = 0u64;
        for i in 0..9 {
            let base = (i % 8) * n;
            for j in 0..n {
                let seed = (base + j) as u64;
                let input = (i * n + j) as u64;
                expected.push(Event::Call(seed, input));
                sum = sum.rotate_left(7) ^ (seed + input);
            }
            for seed in &short[base..base + n] {
                expected.push(Event::Destroy(*seed));
            }
            for j in 0..n {
                let input = (i * n + j) as u64;
                let seed = (16 * n) as u64 + input;
                short[base + j] = seed;
                expected.push(Event::Create(seed));
                expected.push(Event::Call(seed, input));
                sum = sum.rotate_left(7) ^ (seed + input);
            }
        }
        PROVIDER.with_borrow(|provider| {
            assert_eq!(provider.events, expected);
            assert_eq!(provider.alive.len(), 16 * n);
        });
        assert_eq!(checksum, sum);
        objects.destroy();
        PROVIDER.with_borrow(|provider| assert!(provider.alive.is_empty()));
    }
}
