# Method count and live object population

This case measures one interface with 1, 4, 16 or 64 methods across a configurable
population of separately owned objects. It compares TraitPort's ordinary value
interface, Stabby trait objects and static Rust trait objects. Each implementation
owns its contract, provider, workload and timing code.

Each object owns an eight-byte seed. Each method takes a runtime `u64` and a
borrowed UTF-8 string, and returns a `u64`. The method rotates the argument by
`method_index % 63 + 1`, adds the seed with wrapping arithmetic, then XORs the
string length multiplied by `0x10001` and its first byte, or zero for empty text.
The seed is 17. Four separate input streams select the object, method, string
and numeric argument. Strings range from 0 to 256 bytes. Every declared method
participates in the random selection.

## Measurement boundaries

- Loading includes opening the library and binding the selected interface.
- Preparation creates the live population and its handle vector. Each provider
  state has its own allocation. There is no collection API or pooled state.
- The call timer includes input selection, one method call and checksum
  accumulation. Inputs and objects already exist. Each sample warms up with
  up to 50,000 calls before timing.
- Peak RSS is read after calls while the population is alive. It includes the
  process, loader, input strings, handles and provider allocations.
- Standard error reports handle size and handle-vector capacity in bytes.
  These exact sizes explain the population-dependent memory component. They
  exclude provider allocations and shared binding metadata.
- Object destruction occurs after reporting and is outside these timers.

All dynamic calls cross an independently compiled shared library. Static object
construction uses `black_box` to retain trait dispatch. Stabby uses the pinned
nightly toolchain and its static vtable path. This case measures method count
and object count, rather than the number of exported interfaces or Stabby's
stable-toolchain global vtable registry.

## Reproduce a before/after comparison

Build and verify before changing the library:

```sh
cargo build --release --manifest-path benchmark/Cargo.toml \
  -p 'benchmark_interface_scaling_many_methods_*'
python3 benchmark/cases/interface_scaling/many_methods/verify.py
python3 benchmark/cases/interface_scaling/many_methods/measure.py \
  --output local/binding-sharing/before
```

After implementing the library change, rebuild and verify with the same commands,
then run 10 paired rounds against the saved binaries by default.

```sh
python3 benchmark/cases/interface_scaling/many_methods/measure.py \
  --output local/binding-sharing/after \
  --baseline local/binding-sharing/before
```

The measurement script saves binary hashes, environment metadata, every sample,
medians and paired bootstrap confidence intervals. It runs one process at a time,
pins each process to one CPU and shuffles the order each round. The defaults cover 32 and 65,536 objects at all
four method counts. `verify.py` computes results independently in Python and
checks each implementation. The case also follows the common runner's output
and parameter conventions.

## Shared binding measurements

Measured on 2026-12-08 on AArch64 Linux with the pinned nightly toolchain, CPU 0,
21 paired rounds and 1,000,000 timed calls per sample. The before binaries were
saved before changing binding storage. Both versions execute the same workload.
The following medians use 65,536 live objects.

| Methods | Handle bytes, before → after | RSS MiB, before → after | Population creation ms, before → after | Call ns, before → after |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 48 → 48 | 6.99 → 7.05 | 1.637 → 1.649 | 34.63 → 34.85 |
| 4 | 120 → 32 | 11.49 → 6.05 | 1.953 → 2.099 | 50.77 → 36.52 |
| 16 | 408 → 32 | 29.49 → 6.05 | 2.700 → 2.116 | 81.99 → 37.51 |
| 64 | 1,560 → 32 | 101.49 → 6.05 | 5.349 → 2.113 | 92.23 → 39.88 |

Previously, each object contained a copy of every negotiated method entry. The
64-method handle vector occupied 97.5 MiB. Multi-method bindings now share one
immutable method array through host-owned `Arc` references, reducing that vector
to 2 MiB. Object creation and destruction update the reference count. Calls only
read the shared array. Each binding still negotiates its own native and encoded
contracts, and objects retain their original library borrow.

For 64 methods, RSS falls by 94.0%, population creation time by 60.5% and call time
by 56.8%. The paired bootstrap 95% intervals for the latter two reductions are
59.1–62.5% and 56.0–57.8%. The memory reduction comes from eliminating repeated
metadata, rather than changing provider state or string contents.

There are costs. With 32 objects, 16-method calls change from 21.40 to 22.16 ns,
and 64-method calls from 25.02 to 25.58 ns. Smaller populations reduce the memory
saved, while sharing adds a pointer load. With 65,536 objects and four methods,
creation takes 7.5% longer because reference counting costs more than copying
that short array. Interfaces with at most one method retain inline storage,
chosen during macro expansion. Targets without pointer atomics retain arrays
for every interface. Neither choice depends on runtime value lengths.

In the same 64-method population, Stabby records 30.60 ns per call and 7.87 MiB
RSS, while static trait objects record 29.13 ns and 4.57 MiB. TraitPort's shared
bindings remove the large memory growth but do not eliminate its additional
native transport cost. RSS includes each framework's allocation and loader
costs, and is not a measurement of vtable bytes alone.

The original single-method owned-result case was also checked in 21 paired
rounds. Its medians are 205.89 ns before and 207.22 ns after, a 0.64% increase.
The bootstrap interval spans a 0.03% reduction to a 1.60% increase, so this run
does not establish a change in that case. Its samples are in
`local/binding-sharing/owned-samples.json`.

Raw paired samples, binary hashes and confidence intervals for this measurement
are saved under `local/binding-sharing/final/`. The scripts above reproduce the
measurement against any saved baseline.

## Ownership checks

The workspace test run passes 158 tests. After the portable storage alias was
added, the 19 automatic-value tests, 38 value-transport tests and native image
ownership test pass again. Eight compile-fail fixtures cover image lifetimes,
object thread restrictions and owned record contracts. The old host/new plugin
and new host/old plugin combinations pass at all four method counts.

The three shared-binding tests also pass Miri, covering module moves and drops,
independent transport decisions and concurrent module use. Full automatic-value
Miri runs exercise encoded fallback when the interpreter assigns different
addresses to libc functions used in native allocation identities. Seven existing
address-preservation assertions then fail because they expect native transport.
Native shared-library tests cover those paths directly. During this check, the
encoded reply owner was changed to transfer its `Box` with `Box::into_raw`, fixing
the invalidated borrow that Miri found in the previous pointer-plus-forget sequence.
