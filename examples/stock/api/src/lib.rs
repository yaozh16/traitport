use traitport::interface;

#[interface(id = "org.traitport.examples.stock", version = 1)]
pub trait StockItem {
    fn create(quantity: u64) -> Self;
    fn receive(&mut self, units: u64);
    fn quantity(&self) -> u64;
}
