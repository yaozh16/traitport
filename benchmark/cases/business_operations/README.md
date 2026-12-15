# Business operations

Each operation isolates one part of a [business requirement](../../../docs/architecture/coverage-matrix.md). Each executable owns its implementation and timing loop. Compare within a row. A missing host means no equivalent implementation has been measured.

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

- Selection is a host responsibility. Keep each selected image alive through the last object drop. Both assembly hosts accept an optional comma-separated ordered list of distinct IDs from 1 and 2. Only selected implementations are instantiated. Timing starts at parsing and ends at the first result. File caches may be warm. Failure recovery is outside these cases.
- Use native methods for scalar queries, borrowed slices, plugin-owned state and synchronous binary visits. The scan protocol reserves an empty slice for readiness. Check the visitor decision after every delivery. The caller can retain a decoding error and return false. An async stream needs separate cancellation and lifetime handling.
- Use owned records and typed results where the consumer needs ownership or a structured decision. The measured cost includes the selected representation and its destruction. Prepared borrowed inputs exclude construction. Transaction tokens model one open transaction per backend. The worker owns its thread and joins on drop.
- A borrowed future must keep its request, context, service and library alive until completion or cancellation. A blocking call or copied request changes this contract. TraitPort has no entry for this case. Other empty cells likewise mean no measured implementation here. They make no claim about framework limitations.
- The static compiler can see both sides of each call, including callback loops. Treat these numbers as application costs under each implementation. They cannot isolate an indirect call by subtraction.

## Measurements

Run `20261216-021604-987167` on the working tree based on `1645b32`, 21 paired rounds pinned to CPU 0, order seed 712. Each row reports medians. CPU is ns per operation, including a whole scan or batch where applicable. The last column compares TraitPort to the lowest median among measured dynamic alternatives. Negative values favor TraitPort. The ± margin uses the runner's paired 95% bootstrap with 2,000 draws for that pair. Selection of the fastest reference adds uncertainty.

| Operation | Static CPU | TraitPort CPU | dyn-loader CPU | C ABI CPU | TraitPort vs dynamic reference |
| --- | ---: | ---: | ---: | ---: | ---: |
| assemble_pair | 1200.00 | 79130.00 | 114360.00 |  | -30.81% ± 2.70 pp (dyn-loader) |
| assemble_single | 1100.00 | 44470.00 | 65430.00 |  | -32.03% ± 2.35 pp (dyn-loader) |
| async_borrow | 32.07 |  | 56.49 |  |  |
| atomic_batch | 4.59 | 5.69 | 6.77 |  | -15.96% ± 1.41 pp (dyn-loader) |
| batch_progress | 1.68 | 5.67 | 6.67 |  | -14.97% ± 1.24 pp (dyn-loader) |
| cache_ack | 19.90 | 64.05 | 20.90 |  | +206.47% ± 1.37 pp (dyn-loader) |
| drain_gate | 0.76 | 2.77 | 2.77 |  | +0.04% ± 0.13 pp (dyn-loader) |
| effect_plan | 5.19 | 15.60 | 17.85 |  | -12.57% ± 0.51 pp (dyn-loader) |
| event_dispatch | 10.03 | 16.10 | 10.20 |  | +57.76% ± 1.87 pp (dyn-loader) |
| event_move | 59.57 | 156.14 | 54.85 |  | +184.66% ± 2.71 pp (dyn-loader) |
| hook_switch | 1.19 | 35.28 | 2.44 |  | +1344.02% ± 23.93 pp (dyn-loader) |
| policy_map | 683.84 | 680.97 | 683.79 |  | -0.41% ± 0.38 pp (dyn-loader) |
| poll_ready | 522.74 | 540.87 | 548.76 |  | -1.44% ± 1.04 pp (dyn-loader) |
| record_batch | 339.26 | 343.27 | 342.86 |  | +0.12% ± 0.60 pp (dyn-loader) |
| route_batch | 78.77 | 83.48 | 83.08 |  | +0.48% ± 1.07 pp (dyn-loader) |
| scan_all | 27.78 | 191.48 | 190.76 | 190.35 | +0.59% ± 0.35 pp (C) |
| scan_stop | 2.06 | 19.55 | 17.60 | 20.16 | +11.13% ± 1.48 pp (dyn-loader) |
| stream_deadline | 1.86 | 2.90 | 2.91 |  | -0.12% ± 0.55 pp (dyn-loader) |
| stream_reset | 2.93 | 37.26 | 41.70 | 28.67 | +29.98% ± 6.08 pp (C) |
| tool_registry | 3754.41 | 4331.40 | 3805.70 |  | +13.81% ± 0.27 pp (dyn-loader) |
| transaction_finish | 1.55 | 5.50 | 5.50 |  | +0.09% ± 0.64 pp (dyn-loader) |
| try_send | 41.03 | 54.01 | 54.04 |  | -0.06% ± 0.62 pp (dyn-loader) |
| vector_batch | 640.73 | 1031.30 | 646.78 |  | +59.45% ± 0.53 pp (dyn-loader) |
| worker_reply | 3281.01 | 3236.57 | 3264.17 |  | -0.85% ± 0.71 pp (dyn-loader) |

Peak RSS is process-wide in KiB, including setup. Small differences can reflect page residency. Wall time in ns per operation is shown for startup, waiting and suspension.

| Operation | Static RSS | TraitPort RSS | dyn-loader RSS | C ABI RSS | Static wall | TraitPort wall | dyn-loader wall |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| assemble_pair | 1472 | 1572 | 1956 |  | 6271.00 | 80226.00 | 115598.00 |
| assemble_single | 1472 | 1552 | 1812 |  | 6270.00 | 45663.00 | 66624.00 |
| async_borrow | 1472 |  | 1812 |  | 32.17 |  | 56.58 |
| atomic_batch | 1472 | 1616 | 1812 |  |  |  |  |
| batch_progress | 1472 | 1616 | 1812 |  |  |  |  |
| cache_ack | 1544 | 1808 | 1816 |  |  |  |  |
| drain_gate | 1472 | 1616 | 1812 |  |  |  |  |
| effect_plan | 1472 | 1616 | 1812 |  |  |  |  |
| event_dispatch | 1472 | 1620 | 1812 |  |  |  |  |
| event_move | 1476 | 1800 | 1876 |  |  |  |  |
| hook_switch | 1472 | 1800 | 1812 |  |  |  |  |
| policy_map | 1560 | 1692 | 1832 |  |  |  |  |
| poll_ready | 1472 | 1808 | 1876 |  |  |  |  |
| record_batch | 1484 | 1808 | 1820 |  |  |  |  |
| route_batch | 1476 | 1812 | 1812 |  |  |  |  |
| scan_all | 1472 | 1616 | 1812 | 1552 |  |  |  |
| scan_stop | 1472 | 1616 | 1812 | 1552 |  |  |  |
| stream_deadline | 1472 | 1616 | 1812 |  |  |  |  |
| stream_reset | 1468 | 1616 | 1812 | 1552 |  |  |  |
| tool_registry | 1540 | 1808 | 1876 |  |  |  |  |
| transaction_finish | 1472 | 1812 | 1812 |  |  |  |  |
| try_send | 1596 | 1748 | 1812 |  |  |  |  |
| vector_batch | 1484 | 1808 | 1884 |  |  |  |  |
| worker_reply | 1736 | 2000 | 2064 |  | 3297.32 | 3251.45 | 3278.12 |

## What the measurements establish

- TraitPort is fastest or within 1% of the lowest measured dynamic CPU median on 15 of 23 comparable operations. For `route_batch` the uncertainty interval crosses 1%. The two assembly cases use dyn-loader as the only dynamic alternative. Their static hosts pay no library loading cost.
- In a separate allocation diagnostic, the increase in glibc malloc, calloc and realloc calls between 52,000 and 60,000 iterations was divided by 8,000. Both runs used the same 50,000 warm-up iterations. TraitPort averaged 2.25 calls for `hook_switch`, 2.875 for `cache_ack` and 4 for `event_move`. Both static and dyn-loader averaged 0, 0 and 1 respectively. These counts suggest a place to investigate and do not quantify time spent allocating.
- All three implementations averaged 5.5 allocation calls for `vector_batch`. The count alone cannot explain the CPU difference. Likewise, synchronous scheduling decisions, scripted deadlines and a zero-timeout poll cannot establish asynchronous throughput or tail latency.

## Reproduce

From the repository root, build and sample this group without overwriting the full benchmark charts. Then check the release binaries against the independent reference, including all four selection orders.

```sh
(cd benchmark/cases && python3 ../run/main.py --no-update-readme --cases $(dirname business_operations/*/case.toml))
python3 benchmark/cases/business_operations/verify.py
```
