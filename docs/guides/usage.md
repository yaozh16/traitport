<!-- How do I build, call and replace a plugin? -->

# Build and replace a plugin

A TraitPort application has three parts: a shared interface crate, a plugin built
as a native library, and a host that loads that library. The interface stays
compatible while the plugin changes its implementation.

This guide uses the [graph viewer](../../examples/layout/README.md).
Run the commands from the repository root on Linux with Rust, Cargo and
a native linker.

## Declare the shared interface

Add TraitPort to a crate used by both the host and plugin. For a crate
beside this repository, use the following path dependency.

```toml
[dependencies]
traitport = { path = "../TraitPort/crates/traitport", default-features = false }
```

In the [layout API](../../examples/layout/api/src/lib.rs), `Tree` and
`Position` derive `traitport::AbiValue`. The plugin borrows a tree and
returns owned positions.

```rust
#[traitport::interface(id = "example.tree-placement", version = 1)]
pub trait Placement {
    fn place(&self, tree: &Tree) -> Vec<Position>;
}
```

The macro generates `PlacementModule` and `PlacementObject`. A trait with
only instance methods uses the implementation's `Default` constructor.
For an explicit factory returning `Self`, see the
[quick start](../../README.md#quick-start) and the
[interface macro](../../crates/traitport-macros/src/lib.rs).

## Implement and export a plugin

Set the plugin crate's library type in `Cargo.toml`.

```toml
[lib]
crate-type = ["cdylib"]
```

Depend on the shared crate and TraitPort. The [grid plugin](../../examples/layout/grid/src/lib.rs)
implements `Placement` for `Grid` and publishes the implementation with
`traitport::export!(PlacementModule => Grid);`. To publish several interfaces,
list their module and implementation pairs in a single `export!` invocation.

## Load the plugin and call it

Enable the default `loader` feature in the host. Given a library path and
a `Tree`, the host can keep the returned positions after the plugin handle
goes out of scope.

```rust
use layout_api::{Placement, PlacementModule, Position, Tree};
use std::{error::Error, path::Path};
use traitport::Library;

fn place(path: &Path, tree: &Tree) -> Result<Vec<Position>, Box<dyn Error>> {
    // The application selects and trusts the plugin and its native dependencies.
    let image = unsafe { Library::open(path)? };
    let module = PlacementModule::bind(image.module())?;
    let plugin = module.create();
    Ok(plugin.place(tree))
}
```

The [viewer](../../examples/layout/host/src/main.rs) calls the same method
from a topolayout adapter. Rust keeps the image borrowed while the plugin
object is in use. The application manages plugin threads and external
callbacks as described in the [safety contract](../safety/README.md).

## Replace the plugin

Build the viewer with the layered plugin. Install the library at a fixed
path and draw the first map.

```sh
cargo build --release --locked --manifest-path examples/layout/Cargo.toml \
  -p layout-host -p layout-layered
bin=examples/layout/target/release
mkdir -p target/viewer
cp "$bin/liblayout_layered.so" target/viewer/placement.so
"$bin/layout-host" target/viewer/placement.so target/viewer/before.svg
```

Build just the radial plugin and replace the installed file. Start a new
viewer process with the same executable and library path.

```sh
cargo build --release --locked --manifest-path examples/layout/Cargo.toml -p layout-radial
cp "$bin/liblayout_radial.so" target/viewer/placement.next
mv target/viewer/placement.next target/viewer/placement.so
"$bin/layout-host" target/viewer/placement.so target/viewer/after.svg
```

Open `before.svg` and `after.svg` in `target/viewer/`. The same services
now surround the hub. Each process creates fresh plugin state. Keep the
[interface contract](../../README.md#compatibility) compatible across builds.

## Handle loading and binding errors

| Operation | Failure | Action |
| --- | --- | --- |
| `Library::open` | Image, native dependency or bootstrap symbol cannot be loaded | Check the deployed path, dependencies and `export!` declaration |
| `PlacementModule::bind` | No export matches the requested descriptor | Build both sides against the intended interface contract |
| Binding an optional storage form | Plugin lacks that form's export | Enable the matching export in the plugin |

Use [storage selection](storage.md) for collections and bound method calls.
Use [native deployment](deployment.md) for packaging and Linux runtime options.

## Retain a host callback

Give a native interface one lifetime when its factory retains a host callback.
The callback remains available through destruction of the plugin object.

```rust
#[traitport::interface(id = "example.relay", version = 1)]
pub trait Relay<'a> {
    fn register(callback: traitport::U64Callback<'a>) -> Self;
    fn submit(&self, value: u64) -> u64;
}
```

The provider implements the interface for each callback lifetime and supplies
the generated provider trait:

```rust
use api::{Relay, RelayModule, RelayProvider};
use traitport::U64Callback;

struct Listener<'a>(U64Callback<'a>);
impl<'a> Relay<'a> for Listener<'a> {
    fn register(callback: U64Callback<'a>) -> Self { Self(callback) }
    fn submit(&self, value: u64) -> u64 { self.0.call(value) }
}
struct Listeners;
impl RelayProvider for Listeners { type Object<'a> = Listener<'a>; }
traitport::export!(RelayModule => Listeners);
```

The host binds `RelayModule` and borrows its closure through a callback scope:

```rust
let relay = RelayModule::try_from(image.module())?;
let offset = 7u64;
let handler = |value: u64| value + offset;
traitport::U64Callbacks::scope(|source| {
    let listener = relay.register(source.borrow(&handler));
    assert_eq!(listener.submit(12), 19);
});
```

Keep the closure and any images it calls alive for the registration. Calls and
destruction stay on the registration thread. `source.try_inline(handler)` can
move a closure into the callback if it fits two pointer-aligned words and needs
no destructor. On rejection it returns the closure, which can still be borrowed.
For two numeric registration parameters, implement `U64PairHandler` and use
`U64PairCallbacks::scope` with `source.bind(first, second)`.

For text consumed only during one call, use `TextVisitor` as shown in the
[text visitor tests](../../crates/traitport/tests/text_visitor.rs).

For synchronous binary records, declare a native method such as
`fn scan(&self, rows: traitport::ByteVisitor<'_>) -> usize`. The caller
passes `traitport::ByteVisitor::new(&mut accept)`, where `accept` implements
`FnMut(&[u8]) -> bool`. Each slice lives only for that invocation.
The producer must stop when `rows.visit(bytes)` returns `false`. To report a
decoding failure, save the error in the caller's closure and return `false`.
A panic in the callback aborts the process.

The [scan example](../../benchmark/cases/business_operations/scan_stop/crates/traitport/host/src/main.rs)
reserves an empty slice for readiness. This convention belongs to that
interface. Use a distinct tag if empty records are valid data.

## Pass complex owned data

Declare interface records with `AbiOwned`, `repr(C)` and TraitPort's owning
containers. Fields support ordinary reads, iteration, mutation and moves.

```rust
use traitport::data::{String, Vec};

#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Report {
    pub title: String,
    pub tags: Vec<String>,
    pub values: Vec<u64>,
}

#[traitport::interface(id = "example.reports", version = 1)]
pub trait Reports {
    fn inspect(&self, report: &Report) -> u64;
    fn build(&self, request: u64) -> Report;
}
```

Implement `Reports` and `Default` for the provider. Export it with
`traitport::export!(ReportsModule => Store)`. The host uses
`ReportsModule::bind(image.module())?.create()` and calls the trait normally.
No transport option or specialized module is required.

Binding selects argument and result transport independently. Matching native
contracts lend borrowed inputs and move owned fields directly. Scalar results
use a word. Unsupported or incompatible representations use the existing value
codec. This also supports a native borrowed input with an encoded result, or an
encoded input with a native owned result. Derived `AbiRecord` types and primitive
arrays and slices participate in the same automatic selection.

Construct strings from `&str` and vectors with `collect`, `push` or array
conversion. Construct interface results directly in the declared containers to
avoid copying data from standard containers.

For formatted results, write into the final `traitport::data::String`. This
keeps short names inline and avoids allocating a temporary standard string.

```rust
use core::fmt::Write;
use traitport::data::String;

fn tool_name(id: u64) -> String {
    let mut name = String::new();
    write!(name, "tool-{id}").unwrap();
    name
}
```

When the result will be long and you know its approximate byte length, start
with `String::with_capacity` to limit growth during formatting.

TraitPort strings keep up to two machine words of UTF-8 bytes inside the object
(16 bytes on 64-bit targets). Longer strings use a system allocation. The string
object stays three machine words wide. Inline bytes move with the string, while
heap buffers keep their addresses across ownership moves. `reserve` can grow an
inline string onto the heap. `clear` and `pop` retain its reserved capacity.
`from_utf8` and `into_bytes` transfer existing TraitPort heap storage without
copying. Converting inline text into a byte vector allocates its buffer.

The inline representation has a distinct native descriptor. A host and plugin
using different string representations exchange the same canonical encoded
value through ordinary binding.

Owned fields can be extracted, retained and changed after the producer and its
library are dropped. Containers allocate in an explicit system domain on Unix
and Windows. Other targets use encoded transfer into local allocations.
`AbiOwned` rejects custom record destructors. A field with no native capability
keeps the record on the codec path. Existing `AbiValue` records with standard
Rust containers continue to work through encoding.

## Argument storage in encoded calls

For small requests whose encoded arguments all have fixed widths, the host
writes their usual little-endian bytes into stack storage. Integers (including
128-bit and pointer-sized integers), floats, booleans and unit support this
automatically. This also applies to the remaining encoded arguments when a
binding borrows text separately. Existing plugins receive the same bytes.
Hand-written codecs retain their ordinary encoder unless they implement the
`AbiValue::FIXED_ARGUMENT` contract.

## Scalar results in value interfaces

Ordinary module binding automatically returns integers up to 64 bits,
pointer-sized integers, floats, booleans and unit in a word when the provider
supports it. The low bytes carry the canonical little-endian encoding.
Older providers use their original buffer entry. `ScalarModule` and
`export!(scalar_returns; ...)` remain available for existing integrations.

## Borrow a slice of strings

Use `&[Utf8View<'_>]` in a value interface when the provider needs read-only
text for one synchronous call. The caller can reuse the views across calls
as long as their backing strings remain borrowed.

```rust
use traitport::data::Utf8View;

#[traitport::interface(id = "example.keys", version = 1)]
pub trait Index {
    fn count(&self, keys: &[Utf8View<'_>]) -> usize;
}

fn query(index: &impl Index, keys: &[String]) -> usize {
    let views: Vec<_> = keys.iter().map(|key| Utf8View::new(key)).collect();
    index.count(&views)
}
```

Read a key with `as_str()` or `as_bytes()`. Copy the text before retaining it
in provider state. Building the view array takes one entry per key. For a
fixed-size array of string slices, `keys.map(Utf8View::new)` also works.
If you already have a slice of TraitPort strings and will submit it only
once, keep the `&[String]` signature. Creating a new array of views on each
call can cost more than reading the original string headers.

With matching native method descriptors the provider borrows both the
original view array and its bytes. An existing peer using `&[String]` with
the same interface ID, version and method contract remains compatible through
the encoded path. The two declarations have different Rust signatures, so
update local method implementations when migrating an interface crate.

## Borrow text arguments during value calls

Ordinary binding directly borrows `&str` when the other arguments have compatible
native contracts. The specialized bindings below remain available for existing
integrations that separately describe text and custom encoded arguments.

For a value interface with a top-level `&str` argument, the plugin can export
the borrowed-text entry and the host can select its binding.

```rust
// Plugin
traitport::export!(borrowed_text; LookupModule => Index);

// Host
let index = LookupTextModule::bind(image.module())?.create();
let customer_id = index.lookup("customer");
```

The binding requires matching value interface descriptors.

| Condition | Call path |
| --- | --- |
| Layouts match and the method supports borrowed text | Lend strings and encode other arguments separately |
| Layouts match and the method uses ordinary encoding | Encode the full request for that method |
| Text layouts differ or the text export is absent | Use scalar or buffered entries for every method |

Copy borrowed text to retain it. Results use the scalar entry when available or
the provider's reply buffer. Set `AbiValue::INDEPENDENT_ENCODING` for a custom
codec that writes and reads only its own bytes, independent of adjacent arguments.

## Call multiple borrowed-text methods

When a host frequently switches between methods on the same value interface,
the plugin can publish an entry for each method with a top-level `&str`.
The host selects this table at bind time and calls the usual trait methods.

```rust
// Plugin
traitport::export!(text_method_entries; CatalogModule => Inventory);

// Host
let mut catalog = CatalogTextMethodsModule::bind(image.module())?.create();
catalog.restock("tea", 12);
let title = catalog.title("tea");
```

The directory adds two function pointers per text method and the corresponding
plugin adapters for buffered and scalar results. Binding checks the interface
descriptor, the text layout and the directory length. Methods without borrowed
text use the same object's ordinary or scalar entry. A host using this binding
can also load older borrowed-text, scalar and ordinary exports.
