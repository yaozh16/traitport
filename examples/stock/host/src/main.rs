use traitport::Library;
use stock_api::StockItemPackedModule;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .expect("usage: stock-host <plugin.so>");
    // The path must point to a trusted TraitPort plugin.
    let library = unsafe { Library::open(path)? };
    let module = StockItemPackedModule::try_from(library.module())?;
    let mut stock = module.collection(1);

    let item_a = stock.create(10);
    let item_b = stock.create(4);
    stock.receive(item_a, 3);
    println!("Item A: {}", stock.quantity(item_a));
    println!("Item B: {}", stock.quantity(item_b));
    Ok(())
}
