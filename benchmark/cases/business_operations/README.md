# Business operations

Each of the 24 operations isolates one part of a [business requirement](../../../docs/architecture/coverage-matrix.md). Each has ten independent implementations under `<case>/crates/`. Each implementation owns its data types, business logic, calls, result handling and timing loop. Compare implementations of the same operation.

| Case | Requirement | Measured operation |
| --- | --- | --- |
| [drain_gate](drain_gate/case.toml) | [02.01.02](../../../docs/architecture/coverage-layout.md#req-02.01.02) | Read active count and consult pending only on zero. The second query sees both empty and pending queues. |
| [policy_map](policy_map/case.toml) | [02.01.03](../../../docs/architecture/coverage-layout.md#req-02.01.03) | Pack a sorted map of 1, 4, 16 or 64 fields into length-prefixed bytes, then consume all bytes. |
| [event_move](event_move/case.toml) | [02.01.05](../../../docs/architecture/coverage-layout.md#req-02.01.05) | Build and move one event with 8, 32, 128 or 512 bytes. Reject every eighth event with its ID. |
| [record_batch](record_batch/case.toml) | [02.01.04](../../../docs/architecture/coverage-layout.md#req-02.01.04) | Inspect a prepared prefix of 1, 4, 16 or 64 records, including every byte of every path. No database work. |
| [scan_all](scan_all/case.toml) | [04.01.01](../../../docs/architecture/coverage-layout.md#req-04.01.01) | Deliver a ready marker and 64 of 64 binary rows to a synchronous visitor. Include the stopping row. |
| [scan_stop](scan_stop/case.toml) | [05.03.04](../../../docs/architecture/coverage-layout.md#req-05.03.04) | Deliver a ready marker and 7 of 64 binary rows to a synchronous visitor. Include the stopping row. |
| [route_batch](route_batch/case.toml) | [04.02.02](../../../docs/architecture/coverage-layout.md#req-04.02.02) | Read four overlapping index lists against one borrowed batch, returning an ordered digest per route. No queueing. |
| [hook_switch](hook_switch/case.toml) | [05.04.01](../../../docs/architecture/coverage-layout.md#req-05.04.01) | Apply a pre-hook. One in eight calls is denied, one rewritten and the rest pass unchanged. Consume the decision in the host. |
| [vector_batch](vector_batch/case.toml) | [02.03.01](../../../docs/architecture/coverage-layout.md#req-02.03.01) | Produce and consume a matrix of 1 or 8 rows and 32 or 256 floats per row. Check row count before pairing. No model inference. |
| [cache_ack](cache_ack/case.toml) | [05.04.03](../../../docs/architecture/coverage-layout.md#req-05.04.03) | Submit 1, 8 or 64 hash strings and fold accepted, rejected or missing acknowledgements into completed counts. No network. |
| [worker_reply](worker_reply/case.toml) | [04.03.03](../../../docs/architecture/coverage-layout.md#req-04.03.03) | Send one message to a persistent thread, wait on a fresh reply channel. Spawn and shutdown outside timing. |
| [stream_reset](stream_reset/case.toml) | [05.03.01](../../../docs/architecture/coverage-layout.md#req-05.03.01) | Deliver four increments, reset on retry, then deliver eight increments. Final response is separate. Isolate ordering without transport waits. |
| [transaction_finish](transaction_finish/case.toml) | [03.02.01](../../../docs/architecture/coverage-layout.md#req-03.02.01) | Begin on a persistent in-memory backend, stage a write and consume the token on commit or rollback. No durable I/O. |
| [tool_registry](tool_registry/case.toml) | [01.04.02](../../../docs/architecture/coverage-layout.md#req-01.04.02) | Read 32 spec/executor pairs, validate IDs and build a fresh host name index. Inject duplicate names and mismatched IDs. Discovery I/O excluded. |
| [async_borrow](async_borrow/case.toml) | [04.03.01](../../../docs/architecture/coverage-layout.md#req-04.03.01) | Borrow request and context for one boxed future. Wake once, poll again, and consume the result. Single-thread executor, no network. |
| [assemble_single](assemble_single/case.toml) | [01.01.01](../../../docs/architecture/coverage-layout.md#req-01.01.01) | From a fresh process select 1 by ID, load only selected implementations and complete the first ordered request. Exclude process creation. |
| [assemble_pair](assemble_pair/case.toml) | [01.01.01](../../../docs/architecture/coverage-layout.md#req-01.01.01) | From a fresh process select 2,1 by ID, load only selected implementations and complete the first ordered request. Exclude process creation. |
| [event_dispatch](event_dispatch/case.toml) | [01.04.03](../../../docs/architecture/coverage-layout.md#req-01.04.03) | Look up event names in a prepared host registry. Reject unknown events or missing required fields before calling a handler. |
| [try_send](try_send/case.toml) | [04.02.03](../../../docs/architecture/coverage-layout.md#req-04.02.03) | Try one delivery to each of three independent bounded queues. Drain the accepted message, retain the full queue and observe a disconnected receiver. |
| [effect_plan](effect_plan/case.toml) | [04.03.02](../../../docs/architecture/coverage-layout.md#req-04.03.02) | Classify eight calls by effect, marking failed builds in their original slots and deciding whether to serialize the batch. No task execution. |
| [batch_progress](batch_progress/case.toml) | [04.03.04](../../../docs/architecture/coverage-layout.md#req-04.03.04) | Consume up to four synchronous batch completions. Notify a mutable host callback only after success and stop on failure. Exclude async wait and inference. |
| [poll_ready](poll_ready/case.toml) | [05.01.04](../../../docs/architecture/coverage-layout.md#req-05.01.04) | Poll a plugin-owned Unix socket with zero timeout, alternating idle and ready. Include one byte write and drain on ready iterations. Keep the instance alive throughout. |
| [stream_deadline](stream_deadline/case.toml) | [05.03.02](../../../docs/architecture/coverage-layout.md#req-05.03.02) | Classify scripted transport events against first-byte and idle deadlines using a virtual elapsed time. Distinguish timeout, transport error, end and data. No timer or network waits. |
| [atomic_batch](atomic_batch/case.toml) | [05.04.04](../../../docs/architecture/coverage-layout.md#req-05.04.04) | Compare a prefix-preserving write and an atomic override on eight in-memory updates. Alternate success and failure at the fourth item. No durable I/O. |

## Support and measurement

The links below show how each implementation delivers rows and handles an early stop in `scan_stop`. The timer includes the work needed to pass data and consume results through each interface.

| Implementation | Call and data access |
| --- | --- |
| [Direct calls](scan_stop/crates/static_direct_method_calls/) | Call a method on a concrete Rust type. |
| [Function pointers](scan_stop/crates/static_function_pointer_calls/) | Resolve typed Rust function pointers and call them with the receiver. |
| [Trait objects](scan_stop/crates/static_trait_object_calls/) | Call methods through a Rust `dyn` trait object. |
| [C ABI](scan_stop/crates/c_abi_shared_library/) | Bind C symbols and pass pointers, lengths and callback contexts explicitly. The owner supplies the release function for transferred allocations. |
| [TraitPort](scan_stop/crates/traitport/) | Bind the generated module and use its object methods, borrowed views and byte visitors. |
| [dyn-loader](scan_stop/crates/dyn_loader/) | Load the native factory and call the Rust trait through `SafeArcDyn`. |
| [Stabby](scan_stop/crates/stabby/) | Check the export signature and use Stabby trait objects and stable containers. |
| [abi_stable](scan_stop/crates/abi_stable/) | Check the root module and use `sabi_trait` objects with ABI-stable views and owned values. |
| [Fidius](scan_stop/crates/fidius/) | Use generated clients and a host interface for callbacks. For variable prefixes in `record_batch`, `vector_batch` and `cache_ack`, serialize the borrowed slice with the generated method ID. |
| [Wasmtime](scan_stop/crates/wasmtime/) | Call typed WebAssembly exports, transfer buffers through linear memory and use host imports for callbacks. |

- Selection is a host responsibility. Keep each selected image alive through the last object drop. Both assembly hosts accept an optional comma-separated ordered list of distinct IDs from 1 and 2. Only selected implementations are instantiated. Timing starts at parsing and ends at the first result. File caches may be warm. Failure recovery is outside these cases.
- The scan starts with a readiness marker, encoded as an empty slice or a separate tag. Check the visitor decision after every delivery. The caller can retain a decoding error and return false. An async stream needs separate cancellation and lifetime handling.
- In `event_dispatch`, every host prepares the registry and request sequence from the same 13 bytes in a 16-byte-aligned block. This keeps short key comparisons independent of where the linker places separate string literals.
- In `stream_reset`, each provider passes the two lengths through `black_box` together. The first attempt still emits four increments, followed by the reset marker and eight more increments. Runtime lengths limit full loop unrolling and its sensitivity to call-site alignment.
- In `cache_ack`, the TraitPort host prepares the UTF-8 view array alongside its backing keys. The timed loop lends a prefix of that array. As in the C ABI implementation, key construction and view preparation belong to setup.
- In `tool_registry`, the TraitPort plugin formats the name directly into the returned string. Each timed operation still includes formatting, validation and building a fresh host index.
- Use owned records and typed results where the consumer needs ownership or a structured decision. The measured cost includes the selected representation and its destruction. Prepared borrowed inputs exclude construction. Transaction tokens model one open transaction per backend. The worker owns its thread and joins on drop.
- In [async_borrow](async_borrow/crates/), one task borrows the original request and context across a single wake. The second poll reads both inputs. Rust and dyn-loader use boxed futures. Stabby returns a `DynFutureUnsync`. C ABI and abi_stable expose pollable tasks. [TraitPort](async_borrow/crates/traitport/host/src/main.rs) keeps the future in the host and lends the inputs to the plugin on each poll. Fidius and Wasmtime transport the inputs on resume. The operation runs on one thread and measures completion only.
- In `worker_reply`, Wasmtime runs the guest on a persistent host thread. In `poll_ready`, the guest calls host imports to access a Unix socket held in the store. Both cases include the host work in each operation.
- The static compiler can see both sides of each call, including callback loops. Treat these numbers as application costs under each implementation. They cannot isolate an indirect call by subtraction.

## Compare Linux plugin runtimes

The standard measurements use `std`. For a separate Linux runtime comparison,
build the host and its default plugin first. The optional build needs the
pinned nightly and `rust-src`. Run these commands from the repository root.

```sh
cd benchmark
cargo build --release --locked
cargo linux-plugin --locked \
    -p benchmark_business_operations_cache_ack_traitport_plugin_1 \
    -p benchmark_business_operations_event_move_traitport_plugin_1 \
    -p benchmark_business_operations_hook_switch_traitport_plugin_1 \
    -p benchmark_business_operations_record_batch_traitport_plugin_1 \
    -p benchmark_business_operations_tool_registry_traitport_plugin_1
target=$(rustc -vV | sed -n 's/^host: //p')
host=target/release/business_operations_cache_ack_traitport_host
"$host" target/release 80000
"$host" "target/linux-plugin/$target/release" 80000
```

The last two fields are peak RSS in KiB and the checksum. Compare the same
host and iteration count in both runs. See [Linux deployment](../../../docs/guides/deployment.md#build-a-plugin-with-the-linux-no_std-runtime)
for the allocator, panic policy and dependency requirements.

## Measurements

The [current comparison charts](../../../docs/performance/README.md#comparison-charts) cover all ten implementations for every business operation. See the [reproduction steps](#reproduce) to repeat the comparison.

The tables below preserve a historical run with direct calls, dyn-loader, 23 TraitPort cases and three C ABI cases. Blank cells indicate missing samples in that run. The historical `event_dispatch` and `stream_reset` results predate the alignment and loop controls above. Use a fresh baseline for both cases.

Run `20261216-025300-981607` on the working tree based on `0644b1c`, 21 paired rounds pinned to CPU 0, order seed 712. Each row reports medians. CPU is ns per operation, including a whole scan or batch where applicable. The last column compares TraitPort to the lowest median among measured dynamic alternatives. Negative values favor TraitPort. The ± margin uses the runner's paired 95% bootstrap with 2,000 draws for that pair. Selection of the fastest reference adds uncertainty.

| Operation | Static CPU | TraitPort CPU | dyn-loader CPU | C ABI CPU | TraitPort vs dynamic reference |
| --- | ---: | ---: | ---: | ---: | ---: |
| assemble_pair | 1210.00 | 81450.00 | 114560.00 |  | -28.90% ± 2.99 pp (dyn-loader) |
| assemble_single | 1190.00 | 45540.00 | 64820.00 |  | -29.74% ± 3.18 pp (dyn-loader) |
| async_borrow | 32.10 |  | 57.76 |  |  |
| atomic_batch | 4.71 | 5.71 | 6.72 |  | -14.93% ± 1.87 pp (dyn-loader) |
| batch_progress | 1.68 | 5.68 | 6.67 |  | -14.76% ± 1.15 pp (dyn-loader) |
| cache_ack | 19.94 | 23.26 | 20.94 |  | +11.06% ± 1.21 pp (dyn-loader) |
| drain_gate | 0.76 | 2.77 | 2.77 |  | -0.07% ± 0.20 pp (dyn-loader) |
| effect_plan | 5.21 | 15.53 | 17.84 |  | -12.94% ± 0.38 pp (dyn-loader) |
| event_dispatch | 10.03 | 16.12 | 10.16 |  | +58.60% ± 2.04 pp (dyn-loader) |
| event_move | 59.54 | 58.07 | 54.85 |  | +5.88% ± 4.38 pp (dyn-loader) |
| hook_switch | 1.19 | 2.65 | 2.48 |  | +6.98% ± 3.48 pp (dyn-loader) |
| policy_map | 685.01 | 685.67 | 685.01 |  | +0.10% ± 0.82 pp (dyn-loader) |
| poll_ready | 525.68 | 552.88 | 553.39 |  | -0.09% ± 2.22 pp (dyn-loader) |
| record_batch | 340.27 | 346.66 | 343.14 |  | +1.03% ± 0.70 pp (dyn-loader) |
| route_batch | 78.86 | 83.24 | 82.96 |  | +0.34% ± 0.85 pp (dyn-loader) |
| scan_all | 27.82 | 191.76 | 191.11 | 190.53 | +0.65% ± 0.76 pp (C) |
| scan_stop | 2.06 | 19.57 | 17.73 | 20.18 | +10.40% ± 1.97 pp (dyn-loader) |
| stream_deadline | 1.86 | 2.91 | 2.91 |  | +0.03% ± 0.66 pp (dyn-loader) |
| stream_reset | 2.89 | 36.81 | 43.42 | 29.12 | +26.41% ± 9.29 pp (C) |
| tool_registry | 3769.07 | 4339.74 | 3830.00 |  | +13.31% ± 1.01 pp (dyn-loader) |
| transaction_finish | 1.56 | 5.51 | 5.48 |  | +0.51% ± 1.07 pp (dyn-loader) |
| try_send | 41.06 | 54.09 | 54.27 |  | -0.33% ± 0.83 pp (dyn-loader) |
| vector_batch | 642.34 | 654.63 | 647.08 |  | +1.17% ± 0.46 pp (dyn-loader) |
| worker_reply | 3293.94 | 3252.54 | 3280.15 |  | -0.84% ± 1.26 pp (dyn-loader) |

Peak RSS is process-wide in KiB, including setup. Small differences can reflect page residency. Wall time in ns per operation is shown for startup, waiting and suspension.

| Operation | Static RSS | TraitPort RSS | dyn-loader RSS | C ABI RSS | Static wall | TraitPort wall | dyn-loader wall |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| assemble_pair | 1472 | 1572 | 1956 |  | 6371.00 | 82605.00 | 115717.00 |
| assemble_single | 1472 | 1552 | 1812 |  | 6320.00 | 46633.00 | 66124.00 |
| async_borrow | 1472 |  | 1812 |  | 32.24 |  | 57.95 |
| atomic_batch | 1472 | 1616 | 1812 |  |  |  |  |
| batch_progress | 1472 | 1616 | 1812 |  |  |  |  |
| cache_ack | 1544 | 1808 | 1784 |  |  |  |  |
| drain_gate | 1472 | 1616 | 1812 |  |  |  |  |
| effect_plan | 1468 | 1616 | 1812 |  |  |  |  |
| event_dispatch | 1472 | 1620 | 1812 |  |  |  |  |
| event_move | 1476 | 1800 | 1840 |  |  |  |  |
| hook_switch | 1472 | 1796 | 1812 |  |  |  |  |
| policy_map | 1560 | 1692 | 1824 |  |  |  |  |
| poll_ready | 1472 | 1808 | 1876 |  |  |  |  |
| record_batch | 1484 | 1808 | 1820 |  |  |  |  |
| route_batch | 1476 | 1812 | 1780 |  |  |  |  |
| scan_all | 1472 | 1616 | 1812 | 1552 |  |  |  |
| scan_stop | 1472 | 1616 | 1812 | 1552 |  |  |  |
| stream_deadline | 1472 | 1616 | 1812 |  |  |  |  |
| stream_reset | 1464 | 1616 | 1812 | 1552 |  |  |  |
| tool_registry | 1540 | 1808 | 1876 |  |  |  |  |
| transaction_finish | 1472 | 1812 | 1812 |  |  |  |  |
| try_send | 1596 | 1748 | 1812 |  |  |  |  |
| vector_batch | 1484 | 1808 | 1884 |  |  |  |  |
| worker_reply | 1736 | 2000 | 2064 |  | 3308.92 | 3266.28 | 3290.04 |

## Optimization against the previous run

The working tree uses [tagged scalar replies](../../../docs/architecture/README.md) for compatible value interfaces and reserves space before filling a vector from an iterator. The cases, inputs and timing boundaries are unchanged from `0644b1c`. These medians compare separate runs, so their changes are descriptive and have no paired margin.

| Operation | CPU before (ns) | CPU now (ns) | Change | Peak RSS before (KiB) | Peak RSS now (KiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| hook_switch | 35.28 | 2.65 | -92.49% | 1800 | 1796 |
| cache_ack | 64.05 | 23.26 | -63.69% | 1808 | 1808 |
| event_move | 156.14 | 58.07 | -62.81% | 1800 | 1800 |
| vector_batch | 1031.30 | 654.63 | -36.52% | 1808 | 1808 |

- The earlier run was `20261216-021604-987167`. Within the new run, TraitPort is fastest or within 1% of the fastest measured dynamic alternative on 14 of 23 CPU medians and 18 of 23 peak RSS medians. This threshold uses point estimates. See the margins above for close comparisons.
- A separate diagnostic counted the increase in glibc malloc, calloc and realloc calls from 52,000 to 60,000 iterations, with 50,000 warm-up iterations in both. Calls per operation fell from 2.25 to 0 for `hook_switch`, 2.875 to 0 for `cache_ack` and 4 to 1 for `event_move`. The remaining event allocation holds the payload. Both versions averaged 5.5 for `vector_batch`.
- The assembly rows have only one dynamic alternative. The static host pays no loader cost. Synchronous decisions, scripted deadlines and a zero-timeout poll do not establish asynchronous throughput or tail latency.

## Reproduce

From the repository root on Linux, build the hosts and plugins with the pinned Rust toolchain and its `wasm32-unknown-unknown` target. Check all 240 combinations against the independent Python reference, including all four selection orders for the assembly cases.

```sh
cargo build --release --locked --manifest-path benchmark/Cargo.toml \
  -p 'benchmark_business_operations_*'
python3 benchmark/cases/business_operations/verify.py
```

The following command samples all ten implementations and the three complex value controls. It preserves the full benchmark charts.

```sh
(
  cd benchmark/cases &&
  python3 ../run/main.py --no-update-readme \
    --cases $(dirname business_operations/*/case.toml complex_value_calls/*/case.toml)
)
```
