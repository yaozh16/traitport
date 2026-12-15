# Calls with complex values

Compare framework costs for borrowed input and independently owned output.
Each workload uses the same logical fields: an identifier, text, a list of text
values and a numeric vector. Every implementation consumes every field.

| Variant | Timed operation |
| --- | --- |
| [borrowed_single_argument](borrowed_single_argument/README.md) | Borrow one prepared record, inspect all fields in the plugin and return a scalar digest |
| [borrowed_multiple_arguments](borrowed_multiple_arguments/README.md) | Borrow the same record's header and payload as two arguments, inspect all fields and return the same digest |
| [owned_result](owned_result/README.md) | Build an owned result from a scalar request, consume all fields in the host and release the result |

## Mixed record sizes

All three cases use the same 64-operation size cycle. Each combination of
title length, tag count and value count occurs once. The default 100,032
operations cover 1,563 complete cycles.

| Dimension | Sizes in index order |
| --- | --- |
| Title and individual tag lengths (ASCII bytes) | 8, 16, 32, 128 |
| Tags per record | 1, 2, 4, 8 |
| `u64` values per record | 4, 16, 32, 128 |

For zero-based operation `i`, let `a`, `b` and `c` be the three least
significant base-4 digits of `i`, starting with the units digit. They select
the title length, tag count and value count respectively. Tag `t` uses length
index `(a + b + c + t) % 4`. This rotates the first tag's length even for
records containing only one tag. Each cycle contains 16 titles and 60 tags
of each length.

The reported time averages complete operations across this mix. Longer
records contribute more bytes to the digest. Results from the former
fixed-size workload are not directly comparable.

## Measurement boundaries

Framework representations may differ. Native borrow views, stable owned
containers and encoded values retain their respective adaptation costs.
Serialization, copies and temporary releases required by each call remain
inside its timer. The variant READMEs describe the selected representations.

The two borrowing cases use the same `Record { header, payload }` representation,
input corpus and field digest. The single-argument case calls `inspect(&record)`;
the multiple-argument case calls `inspect(&record.header, &record.payload)`.
Each operation inspects one record. Argument count excludes the receiver.
Both cases prepare their inputs before timing and include all required per-call
adaptation and transport. They establish a new baseline after splitting the
former `borrowed_input` case and grouping its fields.

Each case compares the same business contract across all ten implementations.
The three static controls measure direct methods, function pointers and trait
objects. The C ABI shared library is the dynamic reference.

Each framework owns its workload, types and timing code within its crates.
The variants and frameworks do not import common benchmark Rust source.

## Measure the Linux plugin runtime separately

The standard runner builds every TraitPort plugin with `std`. On Linux, the
three complex-value plugins can also use TraitPort's libc allocator and
aborting panic handler. This changes the plugin runtime while preserving the
host, interface, workload and ownership checks. Keep these measurements
separate from the standard comparison.

Run from the repository root with the pinned nightly and its `rust-src`
component. Build the plugins separately so Cargo does not enable the host's
loader in the plugin dependency graph. The separate target directory keeps
the standard plugins intact.

```sh
cd benchmark
cargo build --release --locked
target=$(rustc -vV | sed -n 's/^host: //p')
RUSTFLAGS="-C link-arg=-Wl,-z,defs" cargo build --release --locked \
    --target "$target" --target-dir target/linux-plugin \
    -Zbuild-std=core,alloc --no-default-features --features linux-plugin-runtime \
    -p 'benchmark_complex_value_calls_*_traitport_plugin_a'
```

Run the same host with each plugin directory. The last two output columns
are peak RSS in KiB and the checksum. Compare checksums within each pair and
use repeated samples for timing and memory comparisons.

```sh
for host in target/release/complex_value_calls_*_traitport_host
do
    echo "$host"
    "$host" target/release 100032
    "$host" "target/linux-plugin/$target/release" 100032
done
```

See [Linux plugin deployment](../../../docs/guides/deployment.md#build-a-plugin-with-the-linux-no_std-runtime)
for runtime requirements.
