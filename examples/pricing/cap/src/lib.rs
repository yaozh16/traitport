//! Applies a configurable ceiling to a price expressed in ticks.
use price_rule::{PriceRule, PriceRuleModule};

struct Cap(u64);
impl PriceRule for Cap {
    fn create(setting: u64) -> Self {
        Self(setting)
    }
    fn apply(&self, price: u64) -> u64 {
        price.min(self.0)
    }
}

traitport::export!(PriceRuleModule => Cap);
