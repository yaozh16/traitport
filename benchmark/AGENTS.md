# Benchmark design

- Define the comparison target and timing boundaries before implementing or changing a case. Distinguish dispatch, transport, container operations and complete business tasks. Attribute results only to the work the measurement includes.

- Keep implementations independent. Each implementation owns its business logic, data types, calls, consumption and timing, and follows its framework's interface and ownership contracts. Align input semantics, required work, results and timing boundaries. Avoid introducing shared business abstractions, which could distort framework-specific interface shapes, constrain compiler optimizations and skew comparison results.

- Review data dependencies and generation formulas. Remove accidental relationships that introduce optimization opportunities outside the comparison target. Preserve optimizations that belong to the intended workload. Similar source code does not guarantee comparable executed work.

- Review correctness and comparability separately. Matching outputs and valid ownership establish correctness. Also check which work executes inside the measured region and which work the compiler removes or reuses.

- Investigate unexpected rankings with allocation counts, call paths, generated code and controlled experiments as needed. Establish evidence before attributing differences to framework overhead. Do not tune a case to produce a preferred ranking.

- Keep diagnostic variants separate from the formal case. Use them to identify causes, then correct the workload or implementation responsible. When one implementation departs from agreed conditions, preserve the valid reference and correct that implementation.

- When the workload contract changes, update all affected implementations, independent correctness checks and documentation. Establish a new measurement baseline. Compare performance gains only between versions that execute the same workload contract.
