//! Plugin implementations for this static calling convention.
pub struct PluginA1 {
    seed: u64,
}
impl PluginA1 {
    fn call(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}
pub struct PluginA2 {
    seed: u64,
}
impl PluginA2 {
    fn call(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}
pub struct PluginA3 {
    seed: u64,
}
impl PluginA3 {
    fn call(&self, input: u64) -> u64 {
        input.wrapping_mul(self.seed | 1).wrapping_add(31)
    }
}
pub struct PluginA4 {
    seed: u64,
}
impl PluginA4 {
    fn call(&self, input: u64) -> u64 {
        (input ^ self.seed).rotate_right(17).wrapping_add(97)
    }
}
pub enum Object {
    PluginA1(PluginA1),
    PluginA2(PluginA2),
    PluginA3(PluginA3),
    PluginA4(PluginA4),
}
impl Object {
    pub fn call(&self, input: u64) -> u64 {
        match self {
            Self::PluginA1(object) => object.call(input),
            Self::PluginA2(object) => object.call(input),
            Self::PluginA3(object) => object.call(input),
            Self::PluginA4(object) => object.call(input),
        }
    }
}
pub fn create_plugin_a1(seed: u64) -> Object {
    Object::PluginA1(PluginA1 { seed })
}
pub fn create_plugin_a2(seed: u64) -> Object {
    Object::PluginA2(PluginA2 { seed })
}
pub fn create_plugin_a3(seed: u64) -> Object {
    Object::PluginA3(PluginA3 { seed })
}
pub fn create_plugin_a4(seed: u64) -> Object {
    Object::PluginA4(PluginA4 { seed })
}
