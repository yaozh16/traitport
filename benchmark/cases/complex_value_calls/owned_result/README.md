# Build, consume and release an owned complex result

Each operation sends one `u64` request to a persistent producer, receives an
independently owned report, reads every field and releases the result. The timer
includes result construction, framework adaptation, transport, host consumption
and destruction. Loading, binding, producer construction and warm-up are outside
the measured loop.

The report contains an ID, an ASCII title, ASCII tags and `u64` values.
Request `i + 17` selects the [mixed sizes](../README.md#mixed-record-sizes)
for operation `i` and determines all field contents. Each framework owns its
report definition, constructor, host consumer, verification and timer in its
own crates. Native interface crates define only
the result representation and framework API. Every field contributes
to the digest, including string and sequence lengths. The host incorporates each
digest into the run checksum before dropping the report.

For request `r`, title byte `j` is `a + ((r + j) % 26)`. Tag `t` first derives
`seed = rotate_left(r, 17) XOR ((t + 1) * 0x9e3779b97f4a7c15)`.
Its byte `j` is `a + ((seed + j) % 26)`. Each tag derives its character inputs
from its own seed instead of a shifted title seed. Value `j` is
`7919*r + 17*j + 31`. All additions and multiplications wrap at 64 bits before
the remainder is taken. The digest starts at zero and adds the ID, title
length and bytes, tag count, each tag length and bytes, then value count and
values. Before each addition it rotates left by five bits. The run checksum
rotates left by seven bits and XORs each digest.

One operation is one complete report lifecycle, reported in ns/op. The default
is 100,032 operations. This measures the complete output task, including result
generation, container operations and dispatch. Use scalar call cases to compare
dispatch with less business work.

## Framework representations

| Implementation | Owned result and release |
| --- | --- |
| Static controls | Rust `String` and `Vec` fields, consumed and dropped in the host |
| C ABI | Field pointers and lengths, an owner handle and a release function from the plugin |
| TraitPort | `AbiOwned` report containing TraitPort strings and vectors, built directly and moved through ordinary automatic binding |
| dyn-loader | Rust report returned through the native trait under the shared-toolchain contract |
| Stabby | Stable owned string and vector fields, constructed directly in those containers |
| abi_stable | `RString` and `RVec` fields, constructed directly in those containers |
| Fidius | Serializable report with `PluginAllocated` transport and a decoded host report |
| Wasmtime | Independently allocated guest reply, decoded host report and explicit guest release |

The native stable-container implementations build directly into their result
containers. They do not first build an ordinary Rust report and convert it,
which would add avoidable allocation and copying.

On 64-bit targets, TraitPort strings store up to 16 bytes inline. Half of
the titles and half of the tags fit inline over each complete cycle. The
32-byte and 128-byte strings exercise heap storage. Allocation counts vary
with the report and the framework.

Each host consumes its concrete result type. No common result trait changes
the exported framework contract. Providers construct their own native result
type, and the Wasmtime guest and host each own their byte protocol code.

The C ABI report owns its field views. It keeps the provider allocation alive
until its destructor invokes the provider's release function. Plugin libraries
remain loaded through all result and producer destruction.

Wasmtime encodes the report into an independent guest byte allocation. Its
[guest encoder](crates/wasmtime/plugins/plugin_a/src/wire.rs) and
[host decoder](crates/wasmtime/host/src/wire.rs) use little-endian `u64` words for the ID, lengths and
values. The title is a length followed by bytes. Tags are a count followed by
length-prefixed strings. Values are a count followed by words. The guest returns
the pointer and byte length packed into a `u64`. The host decodes into an owned
report and invokes the guest release entry before returning it to the consumer.
Both guest and host result destruction are inside the measured operation.

## Correctness checks

Before timing, each host runs its local `verification.rs`, retains reports from
two calls and checks every field. It drops the first report, makes another call
and checks the surviving results.
These checks exercise independent ownership and release order. They run outside
timing. The measurement then warms up the same construction and destruction path.

Build and compare all implementations with the standard runner:

```sh
python3 benchmark/run/main.py
```

After building, run the independent arithmetic oracle:

```sh
python3 benchmark/cases/complex_value_calls/owned_result/verify.py
```

The oracle checks 1, 2, 9, 63, 64, 65 and 257 operations for each of the ten implementations.
CPU and wall measurements use the existing eight-column sample protocol. Peak
RSS includes setup and ownership checks as well as measured calls.
