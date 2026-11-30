<!-- Which example demonstrates the TraitPort capability I want to use? -->

# TraitPort examples

| Example | What it demonstrates |
| --- | --- |
| [Pricing](pricing/README.md) | Load different plugins at runtime and call their implementations through the same Rust trait. |
| [Records](records/README.md) | Pass structs with strings and vectors between the host and a plugin. Keep private state across calls and use it in later reports. |
| [Samples](samples/README.md) | Lend a mutable slice to a plugin and let it update the host's buffer in place. |
| [Catalog](catalog/README.md) | Let a plugin call a host closure with borrowed text through `traitport::TextVisitor`. |
| [Stock](stock/README.md) | Keep multiple instances in a plugin-owned packed collection and call their methods by index. |
