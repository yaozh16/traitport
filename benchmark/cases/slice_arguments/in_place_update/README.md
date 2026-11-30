# Update and consume a writable 32-element slice

One operation calls a persistent object to add 17 to every value in a host-owned
32-element slice. The host then reads all 32 updated values into its checksum.
The reported ns/op covers the complete update and consumption.

The host rotates through eight buffers. Before warm-up, buffer `b`, element `j`
is `(b * 32 + j) * 7919 + 31`. Repeated visits continue from the last update.
After warm-up the host resets all eight buffers before starting the main timer.
The reset time is included in preparation. [TraitPort input and consumption loop](crates/traitport/host/src/inputs.rs)

Each implementation owns its provider arithmetic, host loop, timer and verification
source inside its crates. The providers perform the specified wrapping addition
independently. [TraitPort provider arithmetic](crates/traitport/plugins/plugin_a/src/business.rs)

Each operation must expose the updated values in the original host buffer before
consumption.

| Implementation | Transfer and update |
| --- | --- |
| Static controls and dyn-loader | Borrow a native Rust mutable slice |
| C ABI shared library | Borrow an exclusive pointer and length |
| TraitPort | Bind and invoke the generated `apply` method with `&mut [u64]` |
| Stabby and abi_stable | Borrow their stable ABI mutable slice representation |
| Fidius | Encode the current slice, update a decoded vector, return a vector, and copy it into the host buffer |
| Wasmtime | Copy current values to a reusable guest buffer, invoke `apply`, and copy all updated values back |

Loading, binding, Wasm compilation, object creation and initial input allocation
are outside the main interval. Fidius request and reply handling, result release,
and both Wasm transfers occur inside each operation. Each host implements the
specified timing and reset sequence in its own crate.
[TraitPort timing and reset sequence](crates/traitport/host/src/timing.rs)

The persistent object and Wasm transfer buffer are released after timing.

The host checks all final buffer values after timing. Peak RSS includes loading,
preparation and warm-up as in the other cases. This workload measures a complete
write-back task. Its time minus the read-only slice case is not an isolated
write-back measurement because their provider work and consumption differ.

Build the benchmark workspace, then check all ten implementations against an
independent calculation, including repeated visits to every buffer:

```sh
cargo build --release --manifest-path benchmark/Cargo.toml
python3 benchmark/cases/slice_arguments/in_place_update/verify.py
```

Run the comparison through the normal runner:

```sh
python3 benchmark/run/main.py --cases slice_arguments/in_place_update
```
