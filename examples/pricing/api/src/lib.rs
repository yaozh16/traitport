//! The only contract shared by the pricing host and each rule provider.
#![no_std]

#[traitport::interface(id = "org.traitport.examples.price-rule", version = 1)]
pub trait PriceRule {
    fn create(setting: u64) -> Self;
    fn apply(&self, price: u64) -> u64;
}
