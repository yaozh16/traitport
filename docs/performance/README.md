<!-- How do I measure call cost and interpret the report? -->

# Benchmarking

This guide shows how to compare the runtime overhead of plugin frameworks by
measuring CPU time per operation relative to the C ABI shared library baseline
on the same workloads.

## Cases and Implementations

### Cases

Cases live under `benchmark/cases/<category>/<variant>/`. Each variant owns
its workload, timing code and implementation crates. Use the `category/variant`
path with `--cases`. Each category's README describes its variants.

| Timed operation | Case name for `--cases` |
| --- | --- |
| Open a plugin library and bind its interface | [`library_loading/open_and_bind`](../../benchmark/cases/library_loading/open_and_bind/README.md) |
| Create an object, call a method and destroy the object | [`object_lifecycle/create_call_drop_owned_fields`](../../benchmark/cases/object_lifecycle/create_call_drop_owned_fields/README.md) |
| Replace N objects while long-lived objects remain active | [`object_lifecycle/mixed_lifetime_replacement`](../../benchmark/cases/object_lifecycle/mixed_lifetime_replacement/README.md) |
| Call a method on the same object with small private state | [`single_object_calls/small_state`](../../benchmark/cases/single_object_calls/small_state/README.md) |
| Call a method on the same object with large private state | [`single_object_calls/large_state`](../../benchmark/cases/single_object_calls/large_state/README.md) |
| Select and call a random object from one plugin | [`random_object_calls/one_implementation`](../../benchmark/cases/random_object_calls/one_implementation/README.md) |
| Select and call a random object from four plugins | [`random_object_calls/four_implementations`](../../benchmark/cases/random_object_calls/four_implementations/README.md) |
| Call through four chained plugins | [`plugin_chain_calls/four_plugins_scalar_input`](../../benchmark/cases/plugin_chain_calls/four_plugins_scalar_input/README.md) |
| Call through four chained plugins with a packed input word | [`plugin_chain_calls/four_plugins_packed_input`](../../benchmark/cases/plugin_chain_calls/four_plugins_packed_input/README.md) |
| Call recursively through four instances of one plugin | [`plugin_chain_calls/one_plugin_recursive_instances`](../../benchmark/cases/plugin_chain_calls/one_plugin_recursive_instances/README.md) |
| Call a second plugin through one host callback | [`host_callback_calls/single`](../../benchmark/cases/host_callback_calls/single/README.md) |
| Route two or four dependent host callbacks to two target objects | [`host_callback_calls/branching`](../../benchmark/cases/host_callback_calls/branching/README.md) |
| Select and pass a 32-element slice | [`slice_arguments/fixed_length_32`](../../benchmark/cases/slice_arguments/fixed_length_32/README.md) |
| Select and pass a slice of 1 to 256 elements | [`slice_arguments/variable_length_1_to_256`](../../benchmark/cases/slice_arguments/variable_length_1_to_256/README.md) |
| Update a host slice and consume all written values | [`slice_arguments/in_place_update`](../../benchmark/cases/slice_arguments/in_place_update/README.md) |
| Inspect a complete record through one borrowed argument | [`complex_value_calls/borrowed_single_argument`](../../benchmark/cases/complex_value_calls/borrowed_single_argument/README.md) |
| Inspect the same fields through two borrowed arguments | [`complex_value_calls/borrowed_multiple_arguments`](../../benchmark/cases/complex_value_calls/borrowed_multiple_arguments/README.md) |
| Build, consume and release an owned complex result | [`complex_value_calls/owned_result`](../../benchmark/cases/complex_value_calls/owned_result/README.md) |
| Pass a reference to a 7-element array | [`fixed_array_arguments/length_7`](../../benchmark/cases/fixed_array_arguments/length_7/README.md) |
| Pass a reference to a 31-element array | [`fixed_array_arguments/length_31`](../../benchmark/cases/fixed_array_arguments/length_31/README.md) |
| Pass a reference to a 64-element array | [`fixed_array_arguments/length_64`](../../benchmark/cases/fixed_array_arguments/length_64/README.md) |
| Run one of [24 business operations](../../benchmark/cases/business_operations/README.md) with all ten implementations | `business_operations/<case>`, for example `business_operations/scan_stop` |

### Implementations

| Role | Names for `--implementations` |
| --- | --- |
| Static call controls | `static_direct_method_calls`, `static_function_pointer_calls`, `static_trait_object_calls` |
| Dynamic baseline | `c_abi_shared_library` |
| Plugin frameworks | `traitport`, `dyn_loader`, `stabby`, `abi_stable`, `fidius`, `wasmtime` |

### Case metadata

Each variant's `case.toml` declares its execution and presentation settings.
Adding a workload or an integer parameter uses the same runner path.

| Field | Purpose |
| --- | --- |
| `title`, `iterations` | Operation title and default count |
| `order`, `workload`, `variant` | Display order, chart group and optional variant label |
| `operation` | Optional explanation of one timed operation |
| `fixed_iterations` | Preserve the declared count when `--scale` changes, default false |
| `unavailable_implementations` | Implementation names whose results are not applicable, default empty |
| `parameters.<name>` | Integer parameter with `default`, argument `position`, optional `minimum` and `help` |

Parameter positions start at zero after the host's plugin directory and iteration
count arguments. Labels and operation descriptions can use `{parameter_name}`
placeholders. Each run saves the resolved parameters and display metadata under
`environment.json` → `cases`. Reports use that saved snapshot. Regenerating charts
requires these snapshots, so older runs without them need a new measurement.

## Run the comparison

Run from the repository root on Linux with Python 3.11+, the pinned Rust
toolchain and a C toolchain.

### Run all cases and implementations

```sh
python3 benchmark/run/main.py
```

This runs all applicable cases and implementations for 10 rounds by default.
Use `--rounds` to change the count for one run.

### Run selected cases and implementations

Use `--implementations` to rerun one framework across all applicable cases.

```sh
python3 benchmark/run/main.py --implementations traitport
```

Add `--cases` to narrow the run to one or more cases. Omit
`--implementations` to run every applicable implementation of those cases.

```sh
python3 benchmark/run/main.py \
  --cases business_operations/stream_reset \
  --implementations traitport
```

Cargo builds the selected hosts, their plugins and dependencies. The runner
replaces the selected results and retains the latest completed result for
each other pair. It refreshes the comparison charts once every applicable
pair has a result. Use `--no-update-readme` to skip the chart update.

Run without either selection option to measure everything again before
publishing. This full run ignores earlier measurements.

Use `--case-param CASE:NAME=VALUE` to set a case parameter. Repeat the option
to set multiple parameters. `--list` shows available cases, parameters and
defaults. Each case's README describes its workload, parameter meanings and
verification commands.

## Read the results

### Run report

Open `local/bench/log.md` for the latest report or
`local/bench/<run>/report.md` for a specific run. Each `samples.csv` contains
only the new measurements. In `summary.json`, `source_run` identifies the
original run for each retained result.

- **CPU and wall time** are medians in ns per operation. The report gives
  loading and preparation separately in ns per sample.
- **CPU relative to C ABI** uses the current C ABI median for that case.
  The paired margin appears only when both results come from the same run.
- **Peak RSS** is the sample process's peak resident memory.
- **Artifact size** is reported separately for the host and all required
  plugin files combined.

### README comparison tables

Generate the tables from a full run or an incremental report with complete coverage.

- **New run.** Run `python3 benchmark/run/main.py --update-readme`.
- **Existing run.** Run `python3 benchmark/run/readme.py --run local/bench/RUN_DIRECTORY`.

Both commands write to `docs/performance/comparison/`. Use
`--color-threshold PERCENT` to set the difference that reaches full red or green.

## Comparison charts

Bold marks the lowest static value in each row. A red flag (⚑) marks the lowest dynamic value.

### Process CPU time

[![Process CPU time](comparison/cpu_core.svg)](comparison/cpu_core.svg)

### Wall-clock time

[![Wall-clock time](comparison/cpu_wall.svg)](comparison/cpu_wall.svg)

### Peak RSS

[![Peak RSS](comparison/mem_rss.svg)](comparison/mem_rss.svg)

### Total host and plugin binary size

[![Total host and plugin binary size](comparison/storage_binary_size_total.svg)](comparison/storage_binary_size_total.svg)
