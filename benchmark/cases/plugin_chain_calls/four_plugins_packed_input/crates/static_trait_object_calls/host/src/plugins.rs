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
pub trait PluginTraitA {
    fn call(&self, input: u64) -> u64;
}
struct PluginA4 {
    stage: plugin_a4::State,
}
impl PluginTraitA for PluginA4 {
    fn call(&self, input: u64) -> u64 {
        self.stage.call(input)
    }
}
struct PluginA3 {
    stage: plugin_a3::State,
    next: Box<dyn PluginTraitA>,
}
impl PluginTraitA for PluginA3 {
    fn call(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
struct PluginA2 {
    stage: plugin_a2::State,
    next: Box<dyn PluginTraitA>,
}
impl PluginTraitA for PluginA2 {
    fn call(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
struct PluginA1 {
    stage: plugin_a1::State,
    next: Box<dyn PluginTraitA>,
}
impl PluginTraitA for PluginA1 {
    fn call(&self, input: u64) -> u64 {
        self.stage.call(input, |input| self.next.call(input))
    }
}
pub fn create(seed: u64) -> Box<dyn PluginTraitA> {
    black_box(Box::new(PluginA1 {
        stage: plugin_a1::State::new(seed),
        next: black_box(Box::new(PluginA2 {
            stage: plugin_a2::State::new(seed.wrapping_add(1)),
            next: black_box(Box::new(PluginA3 {
                stage: plugin_a3::State::new(seed.wrapping_add(2)),
                next: black_box(Box::new(PluginA4 {
                    stage: plugin_a4::State::new(seed.wrapping_add(3)),
                })),
            })),
        })),
    }))
}
