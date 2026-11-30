# Calls through four chained plugins with packed input

The host calls `PluginA1` through `PluginTraitA`. The call follows
`PluginA1 → PluginA2 → PluginA3 → PluginA4` and returns through each parent.
All implementations use the same four stage calculations. The dynamic
implementations load one library per stage. The static controls use direct
methods, function pointers or trait objects. [Stage implementations](stages)

| Stage | Input passed to the child | Result returned to the caller |
| --- | --- | --- |
| `PluginA1` | Original packed word | Child result plus a fixed offset |
| `PluginA2` | Original packed word | Child result plus an adjustment selected by a flag and two thresholds |
| `PluginA3` | Three-bit table index | Scaled table value with a lower bound and conditional offsets |
| `PluginA4` | Leaf | Entry from an eight-element table |

Bits 0–9 encode a unit count minus one. Bits 10–27 contain three six-bit
extents, each stored minus one. Bits 28–30 select the table entry and bit 31
enables a scaling adjustment. Bits 32–47 encode a magnitude in steps of ten.
Bit 48 enables the threshold adjustment.

The host loads the first plugin, then creates the chain and generates 256
packed inputs from a fixed seed during preparation. Warm-up and timing use the
same loop. The iteration number and previous result select the next input.
The checksum is the sum of all root results. [Measured loop](inputs.rs)

The scalar four-plugin case uses the same call order with short arithmetic
at each stage. [Scalar four-plugin chain](../four_plugins_scalar_input/README.md)
