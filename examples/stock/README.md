<!-- How do I keep plugin instances together in a TraitPort packed collection and call them by index? -->

# Call plugin instances by index with TraitPort

This example shows how a TraitPort packed collection stores plugin instances together in a vector owned by the plugin. The host creates two inventory items and adds three units to the first one by index.

- **Shared interface** — The `stock-api` crate defines `StockItem`, the Rust trait shared by the host and plugin. It declares how to create an item, add units to it, and read its quantity.
- **Plugin** — `stock-plugin` implements `StockItem` for the `InventoryItem` struct and exports it with TraitPort's `packed` option.
- **Host** — `stock-host` creates a collection, keeps the index of each item, and uses those indices to update one item and read both quantities.

![The host creates two items in a plugin-owned collection and uses their indices to update and read the quantities.](call-flow.svg)

## Define the shared trait for a single item

`create` constructs one item with an initial quantity. `receive` uses `&mut self` to change that item's quantity, and `quantity` uses `&self` to read it. [Shared trait](api/src/lib.rs)

```rust
use traitport::interface;

#[interface(id = "org.traitport.examples.stock", version = 1)]
pub trait StockItem {
    fn create(quantity: u64) -> Self;
    fn receive(&mut self, units: u64);
    fn quantity(&self) -> u64;
}
```

## Export the implementation with a packed binding

`InventoryItem` keeps each item's quantity in a private field. The `#[interface]` macro generates `StockItemPackedModule` for the host. The `packed` option in `traitport::export!` makes the implementation available through that module. The plugin allocates, grows, and drops the vector of `InventoryItem` values. [Plugin implementation](plugin/src/lib.rs)

```rust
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
```

## Create items and call them by index

The host opens the library at `path` and binds `StockItemPackedModule`. `collection(1)` reserves space for one item. Each `stock.create` appends an item and returns its index, which stays valid as the collection grows. Use indices from that same collection as the first argument to instance methods. Here `receive(item_a, 3)` updates only the first item's quantity. [Host program](host/src/main.rs)

```rust
use traitport::Library;
use stock_api::StockItemPackedModule;

let library = unsafe { Library::open(path)? };
let module = StockItemPackedModule::try_from(library.module())?;
let mut stock = module.collection(1);

let item_a = stock.create(10);
let item_b = stock.create(4);
stock.receive(item_a, 3);
println!("Item A: {}", stock.quantity(item_a));
println!("Item B: {}", stock.quantity(item_b));
```

## Try it on Linux

From the repository root, build the host and plugin and run them from Cargo's output directory.

```sh
cargo build -p stock-host -p stock-plugin
target/debug/stock-host target/debug/libstock_plugin.so
```

```text
Item A: 13
Item B: 4
```
