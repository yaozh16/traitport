# One borrowed argument

Each operation borrows one existing host record with `inspect(&record)` on a
persistent inspector and returns a scalar digest. The plugin reads the ID,
title, every tag and every
numeric value. One operation includes argument adaptation, transport, field
inspection, scalar result consumption and temporary resource release.

The host prepares 64 records using the [mixed sizes](../README.md#mixed-record-sizes)
before timing. Each `Record` contains a
`Header { id, title }` and a `Payload { tags, values }`. Record `r` contains:

| Field | Content |
| --- | --- |
| `header.id` | `r + 17` |
| `header.title` | ASCII byte `k` is `a + (r + k) % 26` |
| `payload.tags` | Tag `t` byte `k` is `a + (r + 3*t + k) % 26` |
| `payload.values` | Element `j` is `r*7919 + j*17 + 31` |

Iteration `i` borrows record `i % 64`. Starting at zero, the digest applies
`h = h.rotate_left(5).wrapping_add(x)` to the ID, title length and bytes,
tag count and each tag's length and bytes, then value count and values.
The host folds every returned digest with `checksum.rotate_left(7) ^ digest`.
The reported time is ns per inspected record.

The [two-argument](../borrowed_multiple_arguments/README.md) case uses the same
record representation, input corpus, digest and timing boundaries. Argument
count excludes the receiver. This case passes one record reference.

## Framework representations

| Implementation | Borrowed input contract |
| --- | --- |
| Static controls | Rust record reference through direct, function-pointer or trait-object dispatch |
| C ABI shared library | C-layout record with borrowed pointer-length views for every variable-length field |
| TraitPort | `AbiOwned` record with TraitPort owning containers, borrowed through the ordinary automatically negotiated interface |
| dyn-loader | Native Rust record reference through its loaded trait object |
| Stabby | Stable record containing borrowed `Str` text and `Slice` collections |
| abi_stable | Stable record containing borrowed `RStr` text and `RSlice` collections |
| Fidius | Serialize the borrowed host record through the generated client, decode an owned record in the plugin |
| Wasmtime | Encode fields into reusable guest memory and inspect the current encoded record in the guest |

C ABI, Stabby and abi_stable descriptor arrays are prepared with the host
records and borrow their stable allocations. TraitPort prepares its stable owning records before timing and lends them directly.
Fidius prepares host-side records and encodes them anew on every call.
No implementation caches serialized requests or computed digests.

The Wasm wire format uses little-endian `u64` words for the ID and all lengths.
It stores the title bytes, tag count and length-prefixed tag bytes, then the
numeric count and words in field order. The guest receives one pointer-length
pair covering the complete record. The host encodes directly into the
reused guest buffer on every timed operation. The guest traverses these fields
without creating an owned copy of the borrowed record. This is a borrowed-input
contract, so allocating guest-owned strings would add unnecessary work.

## Timing and validation

Loading, binding and Wasm compilation are measured separately. Preparation
creates the persistent object, source records, borrowed descriptors and any
reusable transport buffers. It also checks all records and four extra records
with empty title, tag list, value list or an empty individual tag. Those extra
records are excluded from the timed corpus.

The call path is warmed up before the measured loop. Inputs are immutable, so
warm-up does not change the measured initial state. The object and input corpus
are released after timing. Framework-owned per-call requests, replies and
decoded fields are released inside the measured operation.

Each implementation lives under `crates/<implementation>/`. Each host owns
its `src/workload.rs`, `src/timing.rs` and `src/verification.rs`. Each native
plugin owns its field-digest implementation. Framework interface crates contain
only their public data contracts and binding code. The Wasm host owns its encoder,
and the Wasm plugin owns its reader. No Rust source is included from outside a
crate's directory.

The stateless native inspectors have zero-argument factories. Fidius uses its
zero-configuration unit-plugin API. Its generated `inspect` client accepts a
borrowed host record and serializes it into the declared owned transport argument. TraitPort uses its
method-only value interface, dyn-loader retains its Rust record reference,
and Stabby and abi_stable retain their own stable borrowed-view types. These
API differences implement the same logical input contract.

After building this case with the benchmark runner, verify checksums against
an independent Python field-by-field reference:

```sh
python3 benchmark/cases/complex_value_calls/borrowed_single_argument/verify.py
```

The check runs all ten implementations with operation counts that cross the
64-record wraparound. Use `--implementations traitport c_abi_shared_library` to
check selected implementations.
