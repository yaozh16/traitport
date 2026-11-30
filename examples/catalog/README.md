<!-- How do I receive borrowed text from a plugin through a host callback? -->

# Read plugin text with a text visitor

The host passes a `traitport::TextVisitor` to the catalog plugin. The plugin calls back into the host once per label before `visit_labels` returns. Each callback receives a borrowed `&str`.

- **Shared interface** — The `catalog-api` crate defines `Catalog`, the Rust trait shared by the host and plugin. Its `visit_labels` method takes a text visitor supplied by the host.
- **Plugin** — `catalog-plugin` implements `Catalog` for the `Stationery` struct. A `Stationery` instance owns the labels `Notebook` and `Pencil` and passes each one to the visitor in order.
- **Host** — `catalog-host` supplies the visitor and saves each label for printing after the call.

![The host passes a text visitor to the catalog plugin, which calls back into the host with each label.](call-flow.svg)

## Declare a text visitor in the shared trait

The `create() -> Self` factory selects the TraitPort native binding required by `TextVisitor`. The visitor is available to the plugin for the duration of `visit_labels`. [Shared trait](api/src/lib.rs)

```rust
use traitport::interface;

#[interface(id = "org.traitport.examples.catalog", version = 1)]
pub trait Catalog {
    fn create() -> Self;
    fn visit_labels(&self, visitor: traitport::TextVisitor<'_>);
}
```

## Call the visitor for each plugin-owned label

`Stationery` stores its labels as owned strings. Each `visitor.visit(label)` calls the host synchronously and lends it one `&str` until that callback returns. `traitport::export!` publishes the implementation through the generated `CatalogModule`. [Plugin implementation](plugin/src/lib.rs)

```rust
use catalog_api::{Catalog, CatalogModule};
use traitport::TextVisitor;

struct Stationery {
    labels: Vec<String>,
}

impl Catalog for Stationery {
    fn create() -> Self {
        Self {
            labels: vec![String::from("Notebook"), String::from("Pencil")],
        }
    }

    fn visit_labels(&self, mut visitor: TextVisitor<'_>) {
        for label in &self.labels {
            visitor.visit(label);
        }
    }
}

traitport::export!(CatalogModule => Stationery);
```

## Implement the host callback with a Rust closure

The host opens the library at `path` and binds `CatalogModule`. It defines `collect` as a Rust closure that captures the `labels` vector. `TextVisitor::new` takes a mutable borrow of `collect`. The callback copies each label with `to_owned()` so the host can use the strings after `visit_labels` returns. [Host program](host/src/main.rs)

```rust
use catalog_api::CatalogModule;
use traitport::{Library, TextVisitor};

let library = unsafe { Library::open(path)? };
let module = CatalogModule::bind(library.module())?;
let catalog = module.create();

let mut labels = Vec::new();
let mut collect = |label: &str| labels.push(label.to_owned());
catalog.visit_labels(TextVisitor::new(&mut collect));
println!("{}", labels.join(", "));
```

## Try it on Linux

From the repository root, build the host and plugin and run them from Cargo's output directory.

```sh
cargo build -p catalog-host -p catalog-plugin
target/debug/catalog-host target/debug/libcatalog_plugin.so
```

```text
Notebook, Pencil
```
