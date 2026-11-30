# Repeated plugin-to-plugin calls through branching host callbacks

Each timed operation starts with one host call to a caller plugin. The input
selects a sequence of two or four host callbacks. Each callback makes one call
to a target object. Its result contributes to the next input in the sequence.

The caller sets the low bit of each callback argument to select a target.
The host uses the other 63 bits as the payload. Each route transforms both
the target input and its result. The two targets are instances of the same
implementation with different seeds.

| Input to caller | Callback sequence by target |
| --- | --- |
| Even | 0, 1 |
| Odd | 1, 0, 1, 0 |

The host loads both plugins, creates the objects, binds the callback, and
warms up the call path before timing. Each operation feeds the return value
into the next operation. The reported time per operation includes the whole
callback sequence.

The implementations share the [caller sequence](caller.rs) and the
[host routing](host.rs). The dynamic variants build their own callers and
reuse the target source and compatible interfaces from the single callback
case. Fidius acquires a loaded descriptor for each target instance during the
loading phase.

The static controls keep the same callback boundary and use their respective
dispatch forms for the caller and target methods. The size report covers the
complete host and plugin binaries.
The [single callback case](../single/README.md)
measures one callback with a single target and a smaller arithmetic body.

TraitPort reuses the separate `Caller<'event>` and `Target` interfaces from the
single callback case. The host registers the routing closure with
`U64Callbacks::scope` and `borrow`. The caller plugin stores a
`U64Callback<'event>` and calls it for each step of the shared sequence. The
registration keeps the closure and both target objects borrowed through the
measurement. Both libraries remain loaded until their objects are destroyed.
The [category overview](../README.md) lists each framework callback contract.
