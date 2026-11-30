//! Plugin implementations for this static calling convention.
#[path = "../../../../caller.rs"]
mod caller;
use std::hint::black_box;
pub struct CallbackTarget {
    seed: u64,
}
impl CallbackTarget {
    pub fn call(&self, input: u64) -> u64 {
        input.rotate_left(11) ^ self.seed
    }
}
pub fn create_target(seed: u64) -> CallbackTarget {
    CallbackTarget { seed }
}
pub struct CallbackCaller {
    seed: u64,
    context: u64,
    callback: unsafe extern "C" fn(u64, u64) -> u64,
}
impl CallbackCaller {
    fn new(seed: u64, context: u64, callback: u64) -> Self {
        Self {
            seed,
            context,
            callback: unsafe { std::mem::transmute(callback as usize) },
        }
    }
    fn calculate(&self, input: u64) -> u64 {
        caller::call_callbacks(self.seed, input, |input| unsafe {
            (self.callback)(self.context, input)
        })
    }
}
impl CallbackCaller {
    pub fn call(&self, input: u64) -> u64 {
        self.calculate(input)
    }
}
pub type Object = CallbackCaller;
pub fn create(seed: u64, context: u64, callback: u64) -> Object {
    black_box(CallbackCaller::new(seed, context, callback))
}
