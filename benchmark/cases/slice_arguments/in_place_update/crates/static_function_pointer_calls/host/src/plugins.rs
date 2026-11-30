//! Static ownership and dispatch for this implementation.
use crate::business;
use std::hint::black_box;
pub type Object = business::Calibration;
pub fn create(offset: u64) -> Object {
    black_box(Object::new(offset))
}
