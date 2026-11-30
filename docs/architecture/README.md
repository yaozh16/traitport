<!-- How does the implementation load, bind and invoke a plugin? -->

# Implementation structure

TraitPort generates the binary contract at compile time, resolves it when a plugin
binds, and invokes plugin adapters through the resulting table. The core
library owns erased storage and image borrows. The macro crate supplies the
interface-specific types and adapters.

## Architecture overview

![TraitPort interface generation, host binding and plugin calls](arch.svg)

## Generate a plugin boundary

`traitport-macros` parses a trait into one contract model. The model produces both
the canonical descriptor and the C table signatures. Generated plugin adapters
translate those signatures into calls on the concrete Rust implementation.

`traitport::export!` assembles the exported tables into one static directory and
publishes `traitport_root_v1`. Optional storage forms add entries to that directory.
Their descriptor suffixes keep their table layouts distinct.

## Load and bind an interface

```mermaid
flowchart LR
    A[Library::open] --> B[Native image and bootstrap]
    B --> C[Root export directory]
    C --> D[Generated module binding]
    D --> E[Exact descriptor match]
    E --> F[Borrowed dispatch table]
```

`Library` owns a `libloading::Library` handle and the returned root directory.
`Library::module` borrows the directory. The generated module binding requests
its descriptor through `Module::resolve` and borrows the matched table.

For statically linked plugins or a custom image loader, `Root::module` enters
the same binding path. Its unsafe caller supplies the image lifetime guarantee.

## Invoke and destroy state

An ordinary object's method reads its table entry and calls a plugin adapter.
That adapter accesses the concrete state through the storage representation
chosen for that implementation. A bound method retains the entry and object
borrow across calls. Descriptor comparison and symbol resolution happen during
binding rather than on each call.

For automatic value interfaces with multiple methods, each successful binding
owns one immutable array of negotiated method entries. The module and its objects
share that host allocation through `Arc`. Creating an object retains a reference
instead of copying every method entry. An object can outlive its module binding,
while its `ValueOwner` continues to borrow the loaded image. The last reference
releases the host array. Each plugin state still uses its own destruction entry.
Interfaces with at most one method keep the entry inline, selected during macro
expansion. This choice does not depend on argument lengths or result contents.
Targets without pointer-sized atomic operations retain inline binding arrays.

Storage ownership depends on the selected form:

| Form | State location | Metadata |
| --- | --- | --- |
| Ordinary object | One-word slot or plugin heap | Table reference per object |
| Ordinary collection | Caller vector of slots | One shared table |
| Heap object | Plugin allocation | Direct state pointer and table |
| Buffered object | Caller-selected buffer or plugin heap | Selected placement table |
| Reusable slot | One host allocation sized and aligned for the provider | Placement table and a callback-scoped object |
| Buffered collection | Caller vector of buffers | Parallel table references |
| Tagged collection | Caller vector of buffers | Row tags and origin registry |
| Packed collection | Plugin vector of concrete states | Opaque owner and one table |
| Transient operation | Plugin-local state for one call | Operation table |

Generated destruction adapters release each state in its origin image. The
wire types in [abi.rs](../../crates/traitport/src/abi.rs) document the directory
and borrow layouts. The [safety model](../safety/README.md) defines the invariants
needed to use them.

Use the [source map](code-layout.md) to locate each implementation responsibility
and [development guide](../development.md) to build and check changes.
