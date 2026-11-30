//! Manage this framework's objects and perform its native calls and destruction.
use crate::constants::GROUPS;
use std::hint::black_box;
use wasmtime::{Store, TypedFunc};

pub struct Objects {
    long: Vec<u32>,
    short: Vec<Option<u32>>,
    replacement_count: usize,
}

impl Objects {
    pub fn new(
        replacement_count: usize,
        store: &mut Store<()>,
        create: &TypedFunc<u64, u32>,
    ) -> Self {
        let slots = replacement_count
            .checked_mul(GROUPS)
            .expect("object count overflow");
        slots.checked_mul(2).expect("total object count overflow");
        let long = (0..slots)
            .map(|j| black_box(create.call(&mut *store, black_box(j as u64)).unwrap()))
            .collect();
        let short = (0..slots)
            .map(|j| {
                Some(black_box(
                    create
                        .call(&mut *store, black_box((slots + j) as u64))
                        .unwrap(),
                ))
            })
            .collect();
        Self {
            long,
            short,
            replacement_count,
        }
    }

    pub fn execute(
        &mut self,
        count: u64,
        store: &mut Store<()>,
        create: &TypedFunc<u64, u32>,
        call: &TypedFunc<(u32, u64), u64>,
        destroy: &TypedFunc<u32, ()>,
    ) -> u64 {
        let mut checksum = 0u64;
        let n = self.replacement_count;
        for i in 0..count {
            let base = (i % GROUPS as u64) as usize * n;
            for j in 0..n {
                let input = i.wrapping_mul(n as u64).wrapping_add(j as u64);
                let result = call
                    .call(
                        &mut *store,
                        (black_box(self.long[base + j]), black_box(input)),
                    )
                    .unwrap();
                checksum = checksum.rotate_left(7) ^ black_box(result);
            }
            // Retire the entire group before creating any replacements. This
            // exercises more than the immediately reusable single cached slot.
            for slot in &mut self.short[base..base + n] {
                destroy.call(&mut *store, slot.take().unwrap()).unwrap();
            }
            for j in 0..n {
                let input = i.wrapping_mul(n as u64).wrapping_add(j as u64);
                let seed = (self.long.len() as u64).wrapping_mul(2).wrapping_add(input);
                let object = black_box(create.call(&mut *store, black_box(seed)).unwrap());
                let result = call
                    .call(&mut *store, (black_box(object), black_box(input)))
                    .unwrap();
                checksum = checksum.rotate_left(7) ^ black_box(result);
                self.short[base + j] = Some(object);
            }
        }
        black_box(checksum)
    }

    pub fn destroy(self, store: &mut Store<()>, destroy: &TypedFunc<u32, ()>) {
        for object in self.short.into_iter().flatten().chain(self.long) {
            destroy.call(&mut *store, object).unwrap();
        }
    }
}
