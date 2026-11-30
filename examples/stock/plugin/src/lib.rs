use stock_api::{StockItem, StockItemModule};

struct InventoryItem {
    quantity: u64,
}

impl StockItem for InventoryItem {
    fn create(quantity: u64) -> Self {
        Self { quantity }
    }

    fn receive(&mut self, units: u64) {
        self.quantity = self.quantity.saturating_add(units);
    }

    fn quantity(&self) -> u64 {
        self.quantity
    }
}

traitport::export!(packed; StockItemModule => InventoryItem);
