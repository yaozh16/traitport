//! Manage this framework's objects and perform its native calls and destruction.
use crate::constants::GROUPS;
use std::hint::black_box;

pub struct Objects {
    long: Vec<api::PluginTraitAClient>,
    short: Vec<Option<api::PluginTraitAClient>>,
    replacement_count: usize,
}

impl Objects {
    pub fn new(factory: &fidius::LoadedPlugin, replacement_count: usize) -> Self {
        let slots = replacement_count
            .checked_mul(GROUPS)
            .expect("object count overflow");
        slots.checked_mul(2).expect("total object count overflow");
        let long = (0..slots)
            .map(|j| black_box(api::create(factory, &black_box(j as u64))))
            .collect();
        let short = (0..slots)
            .map(|j| {
                Some(black_box(api::create(
                    factory,
                    &black_box((slots + j) as u64),
                )))
            })
            .collect();
        Self {
            long,
            short,
            replacement_count,
        }
    }

    pub fn execute(&mut self, factory: &fidius::LoadedPlugin, count: u64) -> u64 {
        let mut checksum = 0u64;
        let n = self.replacement_count;
        for i in 0..count {
            let base = (i % GROUPS as u64) as usize * n;
            for j in 0..n {
                let input = i.wrapping_mul(n as u64).wrapping_add(j as u64);
                let result = black_box(&self.long[base + j])
                    .call(&black_box(input))
                    .unwrap();
                checksum = checksum.rotate_left(7) ^ black_box(result);
            }
            // Retire the entire group before creating any replacements. This
            // exercises more than the immediately reusable single cached slot.
            for slot in &mut self.short[base..base + n] {
                drop(slot.take().unwrap());
            }
            for j in 0..n {
                let input = i.wrapping_mul(n as u64).wrapping_add(j as u64);
                let seed = (self.long.len() as u64).wrapping_mul(2).wrapping_add(input);
                let object = black_box(api::create(factory, &black_box(seed)));
                let result = black_box(&object).call(&black_box(input)).unwrap();
                checksum = checksum.rotate_left(7) ^ black_box(result);
                self.short[base + j] = Some(object);
            }
        }
        black_box(checksum)
    }

    pub fn destroy(self) {
        // Match the measured population's retirement order when resetting or finishing.
        for object in self.short.into_iter().flatten().chain(self.long) {
            drop(object);
        }
    }
}
