<!-- How do I use TraitPort to select a plugin at runtime and call it through a shared Rust trait? -->

# Load a pricing rule with TraitPort

This example shows how to use TraitPort to choose a plugin at runtime and call it through a shared Rust trait.

- **Shared interface** — The `price-rule` crate defines `PriceRule`, the Rust trait shared by the host and both plugins. `create(setting)` takes one parameter and constructs a rule. `apply(price)` returns the new price.
- **Plugins** — Two plugins export implementations of `PriceRule`.
  - `price-markup` implements the trait for the `Markup` struct, which adds the supplied amount to the price.
  - `price-cap` implements the trait for the `Cap` struct, which uses the supplied value as the maximum price.
- **Host** — A command-line program named `price-host` takes a starting price followed by a plugin path and one parameter per rule. It loads the selected plugins, applies the rules in order, and prints the final price.

For example, the markup rule adds 7 to 100 to get 107. Applying a cap of 102 next gives a final price of 102.

![The terminal starts price-host, which loads a pricing plugin, calls its rule, and prints the calculated price.](call-flow.svg)

## Define what a pricing rule can do

The host and both plugins use the `PriceRule` trait from the `price-rule` crate. `create` takes the rule's setting. `apply` takes a price and returns the next price. The setting means an amount to add for one plugin and a maximum price for the other. [Shared interface](api/src/lib.rs)

```rust
#[traitport::interface(id = "org.traitport.examples.price-rule", version = 1)]
pub trait PriceRule {
    fn create(setting: u64) -> Self;
    fn apply(&self, price: u64) -> u64;
}
```

The `#[traitport::interface]` macro generates `PriceRuleModule`, which the plugin uses to export the interface and the host uses to bind it.

## Implement the trait in a plugin

`Markup` stores the amount passed to `create` and adds it in `apply`. The plugin builds as a dynamic library, and `traitport::export!` makes `Markup` available through the shared interface. [Markup plugin](markup/src/lib.rs)

```rust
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
```

The cap plugin implements the same trait for `Cap` and exports it with `traitport::export!(PriceRuleModule => Cap)`. Its `apply` returns `price.min(self.0)`, so a price above the cap comes down to the limit. [Cap plugin](cap/src/lib.rs)

## Load and call the rule

For one rule, the host opens the selected library, binds `PriceRuleModule`, creates a rule with the supplied setting, and calls `apply`. The same code works for either plugin. When the command line specifies several rules, the host passes each result to the next rule. [Host implementation](host/src/lib.rs)

```rust
use traitport::Library;
use price_rule::PriceRuleModule;

let library = unsafe { Library::open(path)? };
let module = PriceRuleModule::bind(library.module())?;
let rule = module.create(setting);
let new_price = rule.apply(price);
```

## Try both rules

From the repository root on Linux, build the host and both plugins.

```sh
cargo build --locked --target-dir target -p price-host -p price-markup -p price-cap
```

The first command adds 7 to 100 and prints `107`. The second caps 107 at 102 and prints `102`.

```sh
target/debug/price-host 100 target/debug/libprice_markup.so 7
target/debug/price-host 107 target/debug/libprice_cap.so 102
```

Pass both plugin paths, each followed by its setting, to get `102` in one run.

```sh
target/debug/price-host 100 \
  target/debug/libprice_markup.so 7 \
  target/debug/libprice_cap.so 102
```
