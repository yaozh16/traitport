//! Check complete post-measurement buffer contents against visit counts.
use super::{Inputs, BLOCKS, LENGTH, OFFSET};

impl Inputs {
    pub fn verify(&self, count: u64) {
        // Final-state checks happen after the timer and detect incomplete copy-back.
        for (block, values) in self.0.iter().enumerate() {
            let visits = count / BLOCKS as u64 + u64::from((block as u64) < count % BLOCKS as u64);
            for (index, &value) in values.iter().enumerate() {
                let initial = ((block * LENGTH + index) as u64) * 7919 + 31;
                assert_eq!(value, initial.wrapping_add(visits.wrapping_mul(OFFSET)));
            }
        }
    }
}
