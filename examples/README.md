<!-- Which example demonstrates the TraitPort capability I want to use? -->

# TraitPort examples

Each example is a separate Cargo workspace. Run `cargo build --locked` in the
example directory to build its host and plugins in `target/debug`. Each workspace
has its own lockfile and uses the repository's TraitPort source.

If you copy an example outside this repository, update the `traitport` path in
its workspace `Cargo.toml`. Use the nightly toolchain specified in
[`rust-toolchain.toml`](../rust-toolchain.toml) for the Records example, which
uses Cargo artifact dependencies for its plugin tests.

| Example | What it demonstrates |
| --- | --- |
| [Pricing](pricing/README.md) | Load different plugins at runtime and call their implementations through the same Rust trait. |
| [Records](records/README.md) | Pass structs with strings and vectors between the host and a plugin. Keep private state across calls and use it in later reports. |
| [Samples](samples/README.md) | Lend a mutable slice to a plugin and let it update the host's buffer in place. |
| [Catalog](catalog/README.md) | Let a plugin call a host closure with borrowed text through `traitport::TextVisitor`. |
| [Stock](stock/README.md) | Keep multiple instances in a plugin-owned packed collection and call their methods by index. |
