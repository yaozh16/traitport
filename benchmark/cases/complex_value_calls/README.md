# Calls with complex values

Compare framework costs for borrowed input and independently owned output.
Each workload uses the same logical fields: an identifier, text, a list of text
values and a numeric vector. Every implementation consumes every field.

| Variant | Timed operation |
| --- | --- |
| [borrowed_single_argument](borrowed_single_argument/README.md) | Borrow one prepared record, inspect all fields in the plugin and return a scalar digest |
| [borrowed_multiple_arguments](borrowed_multiple_arguments/README.md) | Borrow the same record's header and payload as two arguments, inspect all fields and return the same digest |
| [owned_result](owned_result/README.md) | Build an owned result from a scalar request, consume all fields in the host and release the result |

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
