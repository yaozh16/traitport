//! Plugin implementations for this static calling convention.
use std::hint::black_box;
struct PluginA4 {
    seed: u64,
}
impl PluginA4 {
    fn call(&self, input: u64) -> u64 {
        let local = (input ^ self.seed).rotate_right(17).wrapping_add(97);
        local
    }
}
struct PluginA3 {
    seed: u64,
    next: PluginA4,
    call_next: fn(&PluginA4, u64) -> u64,
}
impl PluginA3 {
    fn call(&self, input: u64) -> u64 {
        let local = input.wrapping_mul(self.seed | 1).wrapping_add(31);
        (self.call_next)(&self.next, local)
            .rotate_left(3)
            .wrapping_add(self.seed)
    }
}
struct PluginA2 {
    seed: u64,
    next: PluginA3,
    call_next: fn(&PluginA3, u64) -> u64,
}
impl PluginA2 {
    fn call(&self, input: u64) -> u64 {
        let local = input.rotate_left(11) ^ self.seed;
        (self.call_next)(&self.next, local)
            .rotate_left(3)
            .wrapping_add(self.seed)
    }
}
pub struct PluginA1 {
    seed: u64,
    next: PluginA2,
    call_next: fn(&PluginA2, u64) -> u64,
}
impl PluginA1 {
    pub fn call(&self, input: u64) -> u64 {
        let local = input.wrapping_add(self.seed);
        (self.call_next)(&self.next, local)
            .rotate_left(3)
            .wrapping_add(self.seed)
    }
}
pub fn create(_seed: u64) -> PluginA1 {
    black_box(PluginA1 {
        seed: 17,
        next: PluginA2 {
            seed: 18,
            next: PluginA3 {
                seed: 19,
                next: PluginA4 { seed: 20 },
                call_next: black_box(PluginA4::call as fn(&PluginA4, u64) -> u64),
            },
            call_next: black_box(PluginA3::call as fn(&PluginA3, u64) -> u64),
        },
        call_next: black_box(PluginA2::call as fn(&PluginA2, u64) -> u64),
    })
}
pub type Object = PluginA1;
