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
borrow across calls. For methods that take a shared slice, the module's binding
function returns the resolved state address and method entry to the caller.
The compiler can inline the returned closure into the loop. The host compares
descriptors and resolves symbols once during binding.

Automatic value interfaces share one immutable host allocation containing the
validated factory, method entries and codec fallback. Every object holds its
state pointer and a shared binding reference. On pointer-atomic targets this is
a two-word handle backed by `Arc`. An object can outlive its module binding while
its binding continues to borrow the image. Destruction runs in the provider
before releasing the binding. Targets without pointer atomics copy the binding
metadata instead and retain the same lifetime and thread restrictions.

The `automatic@4` transport passes recognized scalar arguments and string or
slice views by value. Other native values use their verified addresses. A scalar
codec can return its word directly. The native descriptor identifies both the
argument representations and the reply prototype before the host restores a
function pointer. Other results retain the native or encoded output protocol.

Shared slices of `data::Utf8View<'_>` use the native argument descriptor
`utf8-slice-v1`. Each entry is a pointer and length borrowing valid UTF-8
for the duration of the call. The sealed slice transport keeps these views
out of owned values and replies. It gives `&[Utf8View<'_>]` and `&[String]`
the same canonical encoding, a count followed by length-prefixed strings.
When only one peer uses views, the encoded adapter checks UTF-8 and builds
local views into the request or decodes owned strings as declared.

For `Option` and `Result` trees with scalar leaves and at most 64 nested
branches, compatible peers can return two words by value. One word holds
the selected scalar. The other carries one bit per branch, starting with the
outermost in the low bit. A set bit means `Some` or `Ok`. `None` ends the path
with a zero payload. Each leaf retains its scalar codec and exact byte width.

For a scalar `Err` and a single `Option` or `Result` inside `Ok`, the host
selects a decoder at compile time that checks the error bit first. On success
it passes the second bit as a constant to the selected inner decoder. Other
shapes retain recursive decoding. Both paths use the same two words.

The `tagged-word-v1` descriptor records the tree in prefix order using `O`
for an option, `R` for a result followed by its success and error subtrees,
and a digit for a scalar width in bytes. For example, `Result<Option<u64>, u64>`
uses `RO88`. An older peer or a different tree cannot match this prototype.
The binding then uses the existing encoded entry. Neither endpoint depends
on the compiler's enum layout.

Methods with the same complete signature share a host dispatcher. Encoded
fallback remains in a separate function so its allocation work does not enlarge
the native call's stack frame. When a value method has at least one argument
and all arguments are borrowed, it uses an out-of-line dispatcher even when
its signature is unique. This keeps
the native entry check in the dispatcher and allows a tail call to the provider.
Other single-method groups keep the native call inline. Receiver mutability,
types, result and codec policy participate in grouping.

A new host can read an `automatic@3` table through its encoded argument entry,
retaining its negotiated result representation. New plugins also export the
scalar-codec and original value entries for older hosts. This compatibility path
does not reinterpret a version 3 native pointer as a version 4 function.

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
