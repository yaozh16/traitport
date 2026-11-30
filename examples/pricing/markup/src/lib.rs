//! Adds a fixed markup to a price expressed in ticks.
use price_rule::{PriceRule, PriceRuleModule};

struct Markup(u64);
impl PriceRule for Markup {
    fn create(setting: u64) -> Self {
        Self(setting)
    }
    fn apply(&self, price: u64) -> u64 {
        price.saturating_add(self.0)
    }
}

traitport::export!(PriceRuleModule => Markup);
