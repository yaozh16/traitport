//! Static ownership and dispatch for this implementation.
use crate::business;
use std::hint::black_box;
pub trait PluginTraitA {
    fn apply(&self, values: &mut [u64]);
}
impl PluginTraitA for business::Calibration {
    fn apply(&self, values: &mut [u64]) {
        business::Calibration::apply(self, values)
    }
}
pub fn create(offset: u64) -> Box<dyn PluginTraitA> {
    black_box(Box::new(business::Calibration::new(offset)))
}
