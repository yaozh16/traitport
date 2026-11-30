# Replace groups of objects while other objects remain alive

Compare object allocation, dispatch and destruction under overlapping lifetimes.
Each implementation uses the same owned String and Vec workload and storage
policy as [create/call/drop](../create_call_drop_owned_fields/README.md).
TraitPort retains its `cached_overflow(256)` export. Each implementation owns its
business types, object loop, timing code and defaults within its crates. Hosts
call their framework directly without a common create/call/destroy adapter.

The host creates eight groups of long-lived objects and eight groups of
short-lived objects. Each group contains **N objects, default 32**. During
operation `i`, group `i % 8` undergoes the following sequence:

1. Call all N long-lived objects and consume their results.
2. Destroy all N short-lived objects in that group.
3. Create N replacements, calling and consuming each new object's result.

One reported operation therefore contains **N destructions, N constructions and
2N method calls**. It is not a time per individual allocation. The live object
count moves from 16N to 15N and back to 16N. Retiring the entire group before
construction exposes the limited capacity of a single-slot allocation cache.
Every framework performs individual object operations through its existing API.

Long-lived seeds are `0..8N`, initial short-lived seeds are `8N..16N`, and new
seeds are `16N + i*N + j`. Both calls use `i*N + j`, where `j` is the position in
the group. The host rotates its checksum left by seven bits and XORs every call
result in execution order. Arithmetic wraps at 64 bits.

Loading and initial construction are measured separately. After warm-up the
host destroys the warm population and reconstructs its initial state outside
the operation timer. This reset contributes to preparation time. The main timer
includes calls, checksum consumption, group destruction and replacement.
Remaining objects are destroyed after measurement. Peak RSS covers the whole
sample, including preparation and warm-up.

## Select the replacement count

```sh
python3 benchmark/run/main.py \
  --cases object_lifecycle/mixed_lifetime_replacement \
  --case-param object_lifecycle/mixed_lifetime_replacement:replacement_count=64
```

Omit `--case-param` for the manifest default N=32. Each standalone host also
defines N=32 in its own constants module. The runner passes the same positive N to
every implementation and records it in `environment.json`, Markdown reports
and generated comparison charts. N changes both work per operation and the
resident population. Compare frameworks at the same N. `--scale` changes the
number of replacement rounds, independently of N.

A host executable also accepts N as its optional third argument:

```sh
benchmark/target/release/object_lifecycle_mixed_lifetime_replacement_traitport_host \
  benchmark/target/release 10000 64
```

## Verify the workload

After a release build, check all ten implementations against an independent
closed-form calculation at N=1,7,32,64, including group wraparound and the
omitted default:

```sh
python3 benchmark/cases/object_lifecycle/mixed_lifetime_replacement/verify.py
```

The C ABI host's tracked-provider test verifies that every group is retired before any
replacement is created, long-lived objects remain valid, and every created
handle is released exactly once:

```sh
cargo test --release --manifest-path benchmark/Cargo.toml \
  -p benchmark_object_lifecycle_mixed_lifetime_replacement_c_abi_shared_library_host \
  --test workload
```
