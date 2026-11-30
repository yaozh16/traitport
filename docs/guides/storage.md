<!-- Which object storage and binding API fits my workload? -->

# Select object storage and method bindings

Start with the ordinary object. Use the table to select storage and
[bind repeated calls](#bind-repeated-calls) when reusing one method.
The examples use `PriceRule` from the [usage guide](usage.md) and a loaded
plugin named `image`.

## Choose a storage form

| Need | API | Plugin export |
| --- | --- | --- |
| One object with inline placement or heap fallback | `PriceRuleObject` | Ordinary |
| One object with a direct heap pointer | `PriceRuleHeapModule` | `heap;` |
| One object with a larger inline buffer | `PriceRuleBufferedModule<WORDS>` | `buffered;` |
| Read-only state passed as a u64 | `PriceRuleU64Module`, with [`U64State`](../../crates/traitport/src/storage.rs) on the provider | `u64_state;` |
| One plugin, one table for all objects | `PriceRuleCollection` | Ordinary |
| One plugin, contiguous private states | `PriceRulePackedModule` | `packed;` |
| Several plugins, ordinary objects | `PriceRuleMixedCollection` or `PriceRuleMixedMethod` | Ordinary |
| Several plugins, heap objects with compact origin indices | `PriceRuleHeapCollection<Index>` | Any `traitport.heap@1` export |
| Several plugins, caller-sized inline buffers | `PriceRuleBufferedCollection<WORDS>` or `PriceRuleTaggedCollection<WORDS, Index>` | `buffered;` |
| Several plugins, fixed capacity and stable, provider-sized slots | `PriceRuleStridedCollection` or `PriceRuleIndexedStridedCollection` | `buffered;` |
| Several plugins, shared blocks for larger states | `PriceRulePooledCollection` | `buffered;` |
| Several plugins, related objects in one arena | `StateArena` and a scoped module | Scoped interface with `StateRegion` |
| Reuse an ordinary object's fallback on the same thread | `PriceRuleObject` | `cached_overflow(max_bytes);` |
| Reuse a heap allocation on the same thread | `PriceRuleHeapModule` | `cached_heap(max_bytes);` |
| Pool state for independently owned heap objects | `PriceRuleHeapModule` | `pooled_heap;` |
| Reuse one slot for successive objects | `PriceRuleBufferedLayout::slot()` | `buffered;` |
| Create, call once and destroy | `PriceRuleTransient` | `transient;` |

Combine optional forms in one export.

```rust
traitport::export!(buffered, packed, heap, transient; PriceRuleModule => Markup);
```

## Align a provider's heap allocations

Use `aligned_heap(N)` to set the provider's minimum heap state alignment.
`N` is a power-of-two byte count. Bind it with `PriceRuleHeapModule`.

```rust
traitport::export!(aligned_heap(32); PriceRuleModule => Markup);
```

Use the target's cache line size, field offset and load width to choose
alignment. Greater alignment can require more space.

## Reuse an allocation on the same thread

Use a thread-local cache for repeated construction and destruction.

| Provider export option | Host binding | Storage eligible for reuse |
| --- | --- | --- |
| `cached_overflow(max_bytes)` | `PriceRuleModule` | Heap fallback for state that exceeds inline size or alignment |
| `cached_heap(max_bytes)` | `PriceRuleHeapModule` | Heap state, including state that could fit in an ordinary inline slot |

Each thread retains at most one vacant allocation per export, up to
`max_bytes`. Dropping an object runs its destructor immediately.
`cached_heap` replaces `heap` when combining export options.

Use process-lifetime images or finish participating threads before unloading.
Thread-local destructors can keep an image resident after its objects drop.
[Rust thread-local destruction](https://doc.rust-lang.org/std/thread/struct.LocalKey.html#platform-specific-behavior)

## Store objects from one plugin

An ordinary collection shares one dispatch table across its instances:

```rust
use price_rule::{PriceRuleCollection, PriceRuleModule};

let module = PriceRuleModule::bind(image.module())?;
let mut rules = PriceRuleCollection::from(module);
let index = rules.create(7);
assert_eq!(rules.apply(index, 100), 107);
```

Each state uses one machine word when its size and alignment fit. Larger or
more aligned states use plugin-allocated heap storage.

For a contiguous vector of concrete private states, use the packed form:

```rust
use price_rule::PriceRulePackedModule;

let module = PriceRulePackedModule::try_from(image.module())?;
let mut rules = module.collection(1024);
let index = rules.create(7);
assert_eq!(rules.apply(index, 100), 107);
```

The plugin owns the packed vector, including growth and destruction. Each
factory call appends an instance and returns an index. Other methods take that
index before their original arguments. Indices stay valid as the collection
grows. Use indices returned by the same collection. An invalid packed index
panics inside a C entry and aborts the process.

For an individual heap object, bind `PriceRuleHeapModule::try_from(image.module())`
and use its factory and methods as with an ordinary module.

## Index heap objects from several plugins

Import `ObjectStore` to insert existing heap objects into a shared collection.
Each row holds the original state pointer and an index into the collection's
table of providers. On a 64-bit host with a one-byte index, the two columns
use nine bytes per reserved row, plus one pointer per reserved provider slot.
This can reduce the cost of random calls across a large working set. Insertion
searches the registered tables and calls through an index require an extra lookup.

```rust
use traitport::ObjectStore;
use price_rule::{PriceRuleHeapCollection, PriceRuleHeapModule};

let first = PriceRuleHeapModule::try_from(first_image.module())?;
let second = PriceRuleHeapModule::try_from(second_image.module())?;
let mut rules = PriceRuleHeapCollection::<u8>::with_capacity(1024);
for provider in [second, first, second] {
    rules.try_push(provider.create(7)).ok().unwrap();
}
let price = rules.apply(1, 100);
```

The default index `u8` represents 256 distinct tables. Use `u16` or `usize` for
a larger roster. If a new table exceeds that limit, `try_push` returns the
original object. Objects from registered tables can still be added. Each
state keeps its address as the collection grows and its provider destroys it
when the collection drops. A host can use this collection with existing heap
plugins, including providers that pool their own allocations.

If the business interface defines `try_push`, insert objects with
`ObjectStore::try_push(&mut rules, object)`.

If a phase repeatedly calls one method, bind its entry once for each provider
already in the collection. The binding accepts the same row indices as the
collection method.

```rust
let apply = rules.bind_apply();
let first_price = apply(0, 100);
let second_price = apply(1, 200);
drop(apply);
```

Binding allocates one function pointer per distinct table. Calls use each
row's existing index to select the entry. Short phases must recover the setup
cost, and large working sets can still favor direct collection calls. A
shared binding can coexist with other shared calls. An exclusive method
binds through a mutable collection borrow. Drop the binding before adding
more objects.

## Pool independently owned heap objects

A provider built with the Rust standard library can export its ordinary and heap
tables with a pool for private heap state.

```rust
traitport::export!(pooled_heap; PriceRuleModule => Markup);
```

To keep other published storage forms, replace `heap` with `pooled_heap` in
the existing export list, for example `buffered, packed, pooled_heap, transient`.

An existing host using `PriceRuleHeapModule` can load this plugin after a
restart. Each handle still owns one object and keeps its address until drop.
The factory packs instances of the concrete provider type into aligned slots.
Dropping a handle runs the provider destructor immediately and returns its slot.
Other live handles can move, call methods or drop independently.

The pool serializes slot allocation and release for each export. Method calls,
business constructors and business destructors run outside its lock. A new
pool starts small and grows by blocks. The last object in a block releases the
block. A few long-lived objects spread across many blocks can keep substantial
storage allocated. Prefer the ordinary heap export for isolated, short-lived
objects when creation and destruction dominate the cost.

Zero-sized states and states too large to share a block use the usual boxed
storage. Allocations made by private fields such as strings and vectors keep
their original allocator.

For a pool that often has many vacant slots, the provider can choose
`pooled_heap(intrusive)` in the same export list. After an object's destructor
finishes, the pool stores the next vacant slot's index in the freed space.
Slots smaller than a machine word use the external list. Both policies reuse
slots in the same order and publish the same heap interface.

This option reduces the pool's memory use when slots are freed while their
blocks are still live. Reusing an embedded index requires reading the vacant
slot itself. For large objects or workloads that immediately replace each
object, the ordinary pool's contiguous list of indices can be faster.

## Store objects from multiple plugins

Collect ordinary objects into a `PriceRuleMixedCollection` when an index can
select any provider. The collection owns each state and retains its origin's
destructor. Binding a method prepares a column of callable addresses. This adds
one pointer per row and removes a table lookup from each subsequent call.

```rust
use price_rule::PriceRuleMixedCollection;

let rules: PriceRuleMixedCollection = [markup.create(7), cap.create(80)]
    .into_iter()
    .collect();
let apply = rules.bind_apply();
assert_eq!((apply(0, 100), apply(1, 100)), (107, 80));
```

Here `markup` and `cap` are ordinary `PriceRuleModule` bindings. The same
collection also supports direct indexed calls such as `rules.apply(1, 100)`.

For an indexed workload dedicated to one method, pass the objects directly to
`PriceRuleMixedMethod::apply([markup.create(7), cap.create(80)])`. The returned
callable owns the objects. It stores each state beside its method entry and
records origin tables starting with the first row that needs a destructor.
A collection of inline states with trivial destruction allocates only the
state-and-method vector. Indices and destruction follow input order.

### Share storage for larger private states

Use a pooled collection when objects from several plugins live together and
individual heap allocations are costly. Each row holds a provider table and one
word for the private state or its address. The host obtains the size and
alignment from the provider's buffered export. The host places states that do
not fit the row in aligned blocks. Shared blocks grow up to 64 KiB. An
exceptionally large or highly aligned state can receive its own allocation.
Each plugin constructs and destroys its own objects, including any allocations
inside them. Both plugins in this example export the `buffered;` form.

```rust
use price_rule::{PriceRuleBufferedLayout, PriceRulePooledCollection};

let markup = PriceRuleBufferedLayout::try_from(markup_image.module())?;
let cap = PriceRuleBufferedLayout::try_from(cap_image.module())?;
let mut rules = PriceRulePooledCollection::with_capacity(2);
let first = rules.create(markup, 7);
let second = rules.create(cap, 80);
assert_eq!((rules.apply(first, 100), rules.apply(second, 100)), (107, 80));
```

`with_capacity` reserves rows. State blocks are allocated as objects arrive.
The returned indices follow insertion order. Dropping the collection destroys
the objects in that order and releases the blocks. Reserved block space stays
with the collection for its lifetime. When most states fit the same inline
capacity, a fixed-width buffered object can give faster random access.

### Reserve stable slots for mixed providers

When the host knows the maximum number of objects, it can reserve a fixed-stride
collection. This suits random access to states of similar size, including states
that require more than machine-word alignment. The host reads the size and
alignment from each provider's buffered directory and reserves one aligned state
array. Each access uses the insertion index to locate the state and its provider
table. State addresses stay stable until the collection is dropped.

```rust
use price_rule::PriceRuleBufferedLayout;

let markup = PriceRuleBufferedLayout::try_from(markup_image.module())?;
let cap = PriceRuleBufferedLayout::try_from(cap_image.module())?;
let mut rules = PriceRuleBufferedLayout::strided(2, &[markup, cap]);
let first = rules.create(markup, 7).unwrap();
let second = rules.create(cap, 80).unwrap();
assert_eq!((rules.apply(first, 100), rules.apply(second, 100)), (107, 80));
```

The factory returns `None` before constructing an object if the slots are full
or the object's size or alignment exceeds the slot layout. A later provider can
use any remaining slot that fits. On drop, each object's provider runs its
destructor in insertion order. Each slot reserves the largest requested size
rounded up to the widest alignment. A few unusually large states can therefore
make a pooled collection more space-efficient.

| `PriceRuleBufferedLayout` constructor | Metadata | Cost per call |
| --- | --- | --- |
| `strided` | One table pointer per row | Direct table lookup |
| `indexed_strided::<u8>` | One byte per row plus one pointer per origin | Extra lookup through the origin index |

`u8` supports 256 distinct tables. At that limit, creation from a new origin
returns `None`. Use `u16` or `usize` for more origins.

### Group states from several plugins in one arena

A host can lend a storage region to a factory. A provider that constructs
another plugin object can pass the same region to its child. Each provider
requests space for its actual private type and supplies its own destructor.
This suits inventories of object graphs whose states stay live together.
Dropping one graph runs its destructors immediately. Its bytes stay reserved
until the arena is dropped.

Declare a region argument on the factory and implement the generated provider
trait as for other scoped objects.

```rust
#[traitport::interface(id = "example.rule-graph", version = 1)]
pub trait Rule<'a> {
    fn create(seed: u64, region: traitport::StateRegion<'a>) -> Self;
    fn quote(&self, bid: u64) -> u64;
}
```

With a bound `RuleModule`, the host can construct several roots. The region
borrows both the arena and the scope supplying the allocator's native code.

```rust
use traitport::{StateArena, StateRegions};

StateRegions::scope(|source| {
    let arena = StateArena::new();
    let region = source.bind(&arena);
    let first = module.create(17, region);
    let second = module.create(42, region);
    consume(first.quote(5), second.quote(5));
});
```

One source can lend several independent arenas. Choose their lifetimes according
to when each group can release its storage. Each allocation has a stable
address. Interleaved construction, alignment and block growth affect how close
two nodes land. A provider that retains child objects implements the scoped
interface for a type carrying those children's lifetimes.

### Reuse storage across object lifetimes

When the host creates one object at a time and calls several methods on it,
reserve a slot from the provider's buffered layout. The host allocates storage
once with the provider's size and alignment. Each factory call constructs a
fresh object there, then destroys it in the provider when the callback returns
or unwinds. The slot retains the image borrow and can serve the next object.

```rust
use price_rule::PriceRuleBufferedLayout;

let mut slot = PriceRuleBufferedLayout::try_from(image.module())?.slot();
let price = slot.create(7, |rule| rule.apply(rule.apply(100)));
assert_eq!(price, 114);
```

The same slot serves one active callback at a time. This saves a per-object
allocation when the private state exceeds the available inline capacity or
alignment. A fitting inline buffer already avoids that allocation. Private
fields such as vectors retain their usual allocation and destruction costs.
Existing plugins that export the buffered interface already advertise the
required layout.

### Choose buffer capacity

A buffered object reserves `WORDS` machine words, with at least one slot for a
fallback pointer. The plugin's size and alignment select inline or heap
placement when the module binds:

```rust
use price_rule::PriceRuleBufferedModule;

let module = PriceRuleBufferedModule::<8>::try_from(image.module())?;
let rule = module.create(7);
assert_eq!(rule.apply(100), 107);
```

Objects with the same interface and capacity can share one vector even when they
come from different plugins. Inline alignment is machine-word alignment.
Oversized or over-aligned states use the plugin's heap adapter. Increasing
capacity increases every object's storage, including objects placed on the heap.
Objects support ordinary moves and have no pinned-address guarantee.

To choose capacity from installed plugin layouts, resolve each layout and
supply the capacities your application supports:

```rust
use price_rule::PriceRuleBufferedLayout;

let layouts = [PriceRuleBufferedLayout::try_from(image.module())?];
let price = traitport::with_buffer_capacity!(&layouts, [1, 2, 4, 8], |WORDS| {
    let module = layouts[0].bind::<WORDS>();
    module.create(7).apply(100)
});
assert_eq!(price, 107);
```

The macro selects the smallest offer that fits every state eligible for inline
placement under the largest offer. Other states keep heap placement. Each branch
must return the same Rust type.

### Choose collection metadata

| Collection | Per-row metadata | Insertion |
| --- | --- | --- |
| `PriceRuleBufferedCollection<WORDS>` | Direct table reference | `push` |
| `PriceRuleTaggedCollection<WORDS, Index>` | Compact index into a registry with one table reference per origin | `try_push` |

```rust
use price_rule::{PriceRuleBufferedModule, PriceRuleTaggedCollection};

let module = PriceRuleBufferedModule::<8>::try_from(image.module())?;
let mut rules = PriceRuleTaggedCollection::<8>::with_capacity(1024);
let index = rules.try_push(module.create(7))
    .unwrap_or_else(|_| panic!("plugin table limit reached"));
assert_eq!(rules.apply(index, 100), 107);
```

Both forms own their states and keep row indices stable. Mutable methods
borrow the whole collection. Use `traitport::ObjectStore` to resolve method name
conflicts.

Tagged collections support 256 origins with `u8` or 65,536 with `u16`. Use
`usize` for the native range. At the limit, `try_push` returns the original
object in `Err` for a new origin.

## Bind repeated calls

### Bind one object

For repeated calls, retain a borrowed method:

```rust
let rule = module.create(7);
let apply = rule.bind_apply();
assert_eq!(apply(100), 107);
```

`module.bind_apply(&rule)` also checks that the object belongs to that module.
It returns `None` on an origin mismatch. Mutable methods take an exclusive borrow
and return an `FnMut` callable. Packed module binders accept their collection
and return an indexed callable.

For a u64 receiver, the bound method retains the provider's encoded value.
The host can register it in a callback, or keep it after the object handle
goes out of scope. The supplying image must remain loaded for every call.

```rust
let apply = u64_module.create(7).bind_apply();
assert_eq!(apply(100), 107);
```

To give a callable ownership of a buffered object, use
`PriceRuleBufferedMethod::apply(rule)`. Dropping that callable destroys the state
through its origin plugin.

### Bind a fixed array from one heap module

When a loop or callback selects among a fixed array of heap objects from one
module, bind its shared method once during setup. For a method named `apply`,
the interface macro generates `bind_apply_array` on `PriceRuleHeapModule`.
Use a provider with a heap export, for example
`traitport::export!(heap; PriceRuleModule => Markup);`.

```rust
use price_rule::PriceRuleHeapModule;

let module = PriceRuleHeapModule::try_from(image.module())?;
let rules = [module.create(7), module.create(12)];
let apply = module.bind_apply_array(&rules).expect("both rules use the same module");
assert_eq!(apply(0, 100), 107);
assert_eq!(apply(1, 100), 112);
```

The returned callable borrows the array and takes the index before the original
arguments. Binding checks each object's origin and returns `None` if an object
belongs to another module. It captures one method entry and one state pointer
per object. Each call selects a state by index. A valid index is in
`0..rules.len()`. A regular `cargo build --release` uses this path.

For a registered callback, move the bound callable into its closure. This keeps
the bound entry and state pointers together. Borrow the closure for the duration
of the registration with `U64Callbacks`.

```rust
use traitport::U64Callbacks;

let route = move |request: u64| apply((request & 1) as usize, request >> 1);
U64Callbacks::scope(|callbacks| {
    let listener = relay.register(callbacks.borrow(&route));
    assert_eq!(listener.submit((100 << 1) | 1), 112);
});
```

See [registering a host callback](usage.md#retain-a-host-callback)
for the `Relay` interface and provider. The same-module array binder needs only a
shared method and the heap binding. Use the collection binding when the objects
come from several plugins.

### Bind a plugin roster

A tagged collection can bind one method across its plugins. Here `markup` and
`cap` are buffered modules with the same capacity:

```rust
use price_rule::{PriceRuleTaggedCollection, PriceRuleTaggedDispatch};

let mut rules = PriceRuleTaggedCollection::<8>::with_capacity(2);
let first = rules.try_push(markup.create(7)).ok().unwrap();
let second = rules.try_push(cap.create(80)).ok().unwrap();
let apply = PriceRuleTaggedDispatch::apply(&rules, [markup, cap])
    .expect("all row origins are present");
assert_eq!((apply(first, 100), apply(second, 100)), (107, 80));
```

The roster can be an array, vector, slice or `traitport::origins![markup, cap]`.
Binding verifies that every stored origin has a matching module. A missing origin
or an unrepresentable roster position returns `None`.

For rows inserted in a known repeating plugin order, use
`PriceRuleCyclicDispatch::apply(&rules, [markup, cap])`. Binding checks every row
against the declared cycle. An empty cycle or an origin mismatch returns `None`.
Calls still take the ordinary global row index.

## Fuse a single-use operation

The transient form creates state, calls one method and destroys that state inside
the plugin. Pass factory arguments and method arguments as separate tuples:

```rust
use price_rule::PriceRuleTransient;

let calls = PriceRuleTransient::try_from(image.module())?;
assert_eq!(calls.apply((7,), (100,)), 107);
```

Each invocation creates fresh state. Use an owned object when later calls must
observe earlier mutations.
