//! Call one generated heap method from several ordinary Rust control-flow shapes.
use dispatch_api::StepHeapObject;

#[inline(never)]
fn scramble(value: u64) -> u64 {
    value.rotate_left(17) ^ value.wrapping_mul(37)
}

pub fn conditional(target: &StepHeapObject<'_>, x: u64) -> u64 {
    let delta = if x < 16 {
        0
    } else {
        scramble(x).wrapping_mul(3)
    };
    target.apply(x).wrapping_add(delta)
}

pub fn always_adjust(target: &StepHeapObject<'_>, x: u64) -> u64 {
    let delta = if x < 16 {
        7
    } else {
        scramble(x).wrapping_mul(3)
    };
    target.apply(x).wrapping_add(delta)
}

pub fn forward(target: &StepHeapObject<'_>, x: u64) -> u64 {
    target.apply(x)
}

/// Exercise the opposite incoming edge and the multiplicative identity.
pub fn conditional_product(target: &StepHeapObject<'_>, x: u64) -> u64 {
    let factor = if x < 16 {
        scramble(x).wrapping_mul(3)
    } else {
        1
    };
    target.apply(x).wrapping_mul(factor)
}
