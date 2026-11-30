//! Plugin implementations for this static calling convention.
#[path = "../../../../stages/plugin_a1.rs"]
mod plugin_a1;
#[path = "../../../../stages/plugin_a2.rs"]
mod plugin_a2;
#[path = "../../../../stages/plugin_a3.rs"]
mod plugin_a3;
#[path = "../../../../stages/plugin_a4.rs"]
mod plugin_a4;
use std::hint::black_box;
struct PluginA4 {
    stage: plugin_a4::State,
}
impl PluginA4 {
    fn call(&self, input: u64) -> u64 {
        self.stage.call(input)
    }
}
struct PluginA3 {
    stage: plugin_a3::State,
    next: PluginA4,
}
impl PluginA3 {
    fn call(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
struct PluginA2 {
    stage: plugin_a2::State,
    next: PluginA3,
}
impl PluginA2 {
    fn call(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
pub struct PluginA1 {
    stage: plugin_a1::State,
    next: PluginA2,
}
impl PluginA1 {
    pub fn call(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
pub fn create(seed: u64) -> PluginA1 {
    black_box(PluginA1 {
        stage: plugin_a1::State::new(seed),
        next: PluginA2 {
            stage: plugin_a2::State::new(seed.wrapping_add(1)),
            next: PluginA3 {
                stage: plugin_a3::State::new(seed.wrapping_add(2)),
                next: PluginA4 {
                    stage: plugin_a4::State::new(seed.wrapping_add(3)),
                },
            },
        },
    })
}
