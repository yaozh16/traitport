//! Plugin implementations for this static calling convention.
use std::hint::black_box;
pub trait PluginTraitA {
    fn call(&self, input: u64) -> u64;
}
struct PluginA4 {
    seed: u64,
}
impl PluginTraitA for PluginA4 {
    fn call(&self, input: u64) -> u64 {
        let local = (input ^ self.seed).rotate_right(17).wrapping_add(97);
        local
    }
}
struct PluginA3 {
    seed: u64,
    next: Box<dyn PluginTraitA>,
}
impl PluginTraitA for PluginA3 {
    fn call(&self, input: u64) -> u64 {
        let local = input.wrapping_mul(self.seed | 1).wrapping_add(31);
        self.next.call(local).rotate_left(3).wrapping_add(self.seed)
    }
}
struct PluginA2 {
    seed: u64,
    next: Box<dyn PluginTraitA>,
}
impl PluginTraitA for PluginA2 {
    fn call(&self, input: u64) -> u64 {
        let local = input.rotate_left(11) ^ self.seed;
        self.next.call(local).rotate_left(3).wrapping_add(self.seed)
    }
}
struct PluginA1 {
    seed: u64,
    next: Box<dyn PluginTraitA>,
}
impl PluginTraitA for PluginA1 {
    fn call(&self, input: u64) -> u64 {
        let local = input.wrapping_add(self.seed);
        self.next.call(local).rotate_left(3).wrapping_add(self.seed)
    }
}
pub fn create(_seed: u64) -> Box<dyn PluginTraitA> {
    black_box(Box::new(PluginA1 {
        seed: 17,
        next: black_box(Box::new(PluginA2 {
            seed: 18,
            next: black_box(Box::new(PluginA3 {
                seed: 19,
                next: black_box(Box::new(PluginA4 { seed: 20 })),
            })),
        })),
    }))
}
