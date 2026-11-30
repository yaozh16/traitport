<!-- Which invariants make native calls and destruction safe? -->

# Safety of native calls

TraitPort's safe bindings rely on trusted plugin code, an exact interface match,
and a loaded image that outlives its objects. Rust borrows enforce object and
method lifetimes. The application controls native code loading and any work that
escapes those borrows, such as plugin threads or external callbacks.

## Establish trust before loading

Before calling `Library::open`, confirm that the plugin and its dependencies
are trusted to implement their advertised contracts. Loading can execute native
initializers before binding. Binding selects the call table by descriptor.

For a linked plugin or custom loader, `Root::module` has the same contract and
lifetime obligations. Keep the directory, tables, code and data available until
all derived bindings and objects are dropped.

## Keep state paired with its origin

Each object retains its origin table for calls and destruction. Binding through
a module returns `None` when its table differs from the object's.

Inline state follows Rust move rules and preserves interior mutability through
shared receivers. Collections retain each state's origin for destruction. A
failed insertion preserves the original owner.

## Preserve borrows during invocation

Shared methods borrow the state. Exclusive methods borrow it mutably. A bound
method retains the corresponding borrow through its last use. Keep erased
owners on their owning thread.

- **Indexed calls.** Calls check the row index.
- **Tagged binding.** Binding checks that the supplied modules cover every used origin.
- **Cyclic binding.** Binding checks the supplied plugin sequence against every row.

Generated C entries use a non-unwinding ABI. A panic escaping a plugin factory,
method or destructor aborts the process. Use the interface's ordinary result
values to represent recoverable application failures.

## Release resources before unloading code

Keep the library loaded until these obligations are complete.

- Drop the objects, collections and callables that borrow the library. Rust
  enforces this for generated owners and callables.
- Stop and join plugin-owned threads.
- Unregister external callbacks and finish any thread-local storage or other
  external use of the plugin's code.

## Keep allocator policies local to each image

A plugin's heap objects and packed vectors use its allocator and destructor.
Caller-owned collection buffers use the caller's allocator. Each image can
choose its own policy within the same binary contract. See the
[deployment guide](../guides/deployment.md#set-a-large-allocation-policy) for
the optional Linux page allocator.

See [development checks](../development.md) for lifetime, origin and allocator
verification commands.
