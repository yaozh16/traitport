# Slice arguments

Pass borrowed slices with a fixed or varying runtime length, or update a host buffer.

| Variant | Timed workload |
| --- | --- |
| [fixed_length_32](fixed_length_32/README.md) | Repeated calls with borrowed 32-element slices |
| [variable_length_1_to_256](variable_length_1_to_256/README.md) | Repeated calls with borrowed variable-length slices (1 to 256 elements) |
| [in_place_update](in_place_update/README.md) | Update a writable 32-element slice and consume all values in the host |
