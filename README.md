<!-- What does TraitPort offer, how fast is it, and how do users start? -->

<div align="center">

# TraitPort

**Independently replaceable Rust plugins with low-overhead native calls.**

![Status](https://img.shields.io/badge/status-experimental-orange?style=flat-square)
[![License](https://img.shields.io/badge/license-MulanPSL--2.0-blue?style=flat-square)](https://github.com/yaozh16/traitport/blob/master/LICENSE)

[Performance](#performance) · [Examples](#examples) · [Quick start](#quick-start) · [Usage guide](https://github.com/yaozh16/traitport/blob/master/docs/guides/usage.md) · [Compatibility](#compatibility) · [Documentation](#documentation)

</div>

TraitPort lets a Rust application load independently built native plugins through
an explicit binary interface. The application shares an interface crate with its
plugins and selects implementations by library path.

Use it when plugin code and private state must change without rebuilding the
application. Replacement installs a compatible library and restarts the caller.
The project is experimental. The runnable deployment examples target Linux.

![TraitPort: the host loads and binds Plugin A through Trait A, Plugin A calls Plugin B through Trait B, and a plugin tree evolves through independent updates](https://raw.githubusercontent.com/yaozh16/traitport/master/assets/plugin-chain.gif)

The host calls Plugin A through a shared trait. Plugin A can load Plugin B and
call it through another trait, forming a system of native plugins. Update and
ship each plugin independently while keeping its shared trait contract compatible.
The host and other plugins do not need to be rebuilt or redistributed.

## Why TraitPort

- **Lower update costs:** Ship plugin updates without rebuilding or redistributing the host.
- **Low runtime overhead:** Keep CPU and memory costs low for frequent plugin calls and large object collections.
- **Safe object lifetimes:** Keep plugin objects and their code valid until their last use.

## Performance

<details open>
<summary>Process CPU time</summary>

[![TraitPort benchmark comparison of median CPU time per operation][cpu-core]][cpu-core]

</details>

<details>
<summary>Wall-clock time</summary>

[![TraitPort benchmark comparison of median wall-clock time per operation][cpu-wall]][cpu-wall]

</details>

<details>
<summary>Peak RSS</summary>

[![TraitPort benchmark comparison of median peak resident memory][mem-rss]][mem-rss]

</details>

<details>
<summary>Total host and plugin binary size</summary>

[![TraitPort benchmark comparison of total host and plugin binary size][storage-binary-size-total]][storage-binary-size-total]

</details>

[cpu-core]: https://raw.githubusercontent.com/yaozh16/traitport/master/docs/performance/comparison/cpu_core.svg
[cpu-wall]: https://raw.githubusercontent.com/yaozh16/traitport/master/docs/performance/comparison/cpu_wall.svg
[mem-rss]: https://raw.githubusercontent.com/yaozh16/traitport/master/docs/performance/comparison/mem_rss.svg
[storage-binary-size-total]: https://raw.githubusercontent.com/yaozh16/traitport/master/docs/performance/comparison/storage_binary_size_total.svg

See the [benchmark cases, commands and results](https://github.com/yaozh16/traitport/blob/master/docs/performance/README.md).

## Examples

**Plugin replacement** · [PluginA code](#export-plugina)

![The host stops, PluginA disconnects from PluginTraitA, and AltPluginA takes its place. The same host binary restarts and calls AltPluginA.](https://raw.githubusercontent.com/yaozh16/traitport/master/assets/plugin-swap.gif)

**Graph layout** · [Rust code][layout-source] · [Build and run][layout-guide]

[![The same layout-host executable loads one of three independently compiled Placement plugins to draw a layered, grid or radial service map.][layout-diagram]][layout-diagram]

[layout-source]: https://github.com/yaozh16/traitport/tree/master/examples/layout
[layout-guide]: https://github.com/yaozh16/traitport/blob/master/examples/layout/README.md#try-all-three-plugins
[layout-diagram]: https://raw.githubusercontent.com/yaozh16/traitport/master/examples/layout/build-and-run.svg

## Quick start

To install TraitPort from crates.io, run this command in each of the three
crates in this example (the shared interface, the plugin, and the host).

```sh
cargo add traitport
```

To build from a local checkout, use a [path dependency](https://github.com/yaozh16/traitport/blob/master/docs/guides/usage.md#declare-the-shared-interface).

The host loads a Rust plugin at runtime and calls it through a shared trait.

- **Shared interface** — A trait `PluginTraitA` declares the `create` factory and the `call` method.
- **Plugin** — A shared library exports a struct `PluginA` implementing the trait.
- **Host** — A host program loads the library and uses `PluginTraitAModule::bind` to bind its exported implementation of `PluginTraitA`. It then creates an object and calls `object.call(100)`.

### Declare the interface

In the shared crate `plugin-api`, declare a factory and an instance method.

```rust
#[traitport::interface(id = "example.plugin-a", version = 1)]
pub trait PluginTraitA {
    fn create(state: u64) -> Self;
    fn call(&self, input: u64) -> u64;
}
```

TraitPort generates `PluginTraitAModule` for this trait.

### Export PluginA

Build the `plugin-a` crate as a `cdylib`. Each object keeps the state supplied
by the host and adds it to the input.

```rust
use plugin_api::{PluginTraitA, PluginTraitAModule};

struct PluginA(u64);

impl PluginTraitA for PluginA {
    fn create(state: u64) -> Self {
        Self(state)
    }

    fn call(&self, input: u64) -> u64 {
        input.saturating_add(self.0)
    }
}

traitport::export!(PluginTraitAModule => PluginA);
```

### Call the plugin from the host

On Linux, load the shared library, bind the interface, and create an object.

```rust
use traitport::Library;
use plugin_api::PluginTraitAModule;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load a trusted plugin and its native dependencies.
    let image = unsafe { Library::open("target/release/libplugin_a.so")? };
    let module = PluginTraitAModule::bind(image.module())?;
    let object = module.create(7);
    assert_eq!(object.call(100), 107);
    Ok(())
}
```

For a runnable example with build and replacement commands, see the
[usage guide](https://github.com/yaozh16/traitport/blob/master/docs/guides/usage.md).

## Compatibility

Build the host and plugin for a compatible target ABI. To update a plugin
independently, keep exporting the interface the host expects.

| Component | Compatibility rule |
| --- | --- |
| Implementation | The concrete type, method bodies and private state layout can change. |
| Interface | Keep the same ID, version and ordered list of method names. |
| Each method | Keep the receiver, argument types and return type. Parameter names can change. |

For example, changing `call(&self, …)` to `call(&mut self, …)` breaks the
contract even if the version stays the same. If no export matches,
`PluginTraitAModule::bind` returns an error before the host creates an object.

Load only [trusted libraries and dependencies](https://github.com/yaozh16/traitport/blob/master/docs/safety/README.md#establish-trust-before-loading).
Native initializers can run before binding.

## Documentation

| Task | Document |
| --- | --- |
| Understand project terminology | [Concepts](https://github.com/yaozh16/traitport/blob/master/docs/concept.md) |
| Build, call and replace a plugin | [Usage](https://github.com/yaozh16/traitport/blob/master/docs/guides/usage.md) |
| Find an example by TraitPort capability | [Examples](https://github.com/yaozh16/traitport/blob/master/examples/README.md) |
| Select object storage and method bindings | [Storage](https://github.com/yaozh16/traitport/blob/master/docs/guides/storage.md) |
| Package a native Linux application | [Deployment](https://github.com/yaozh16/traitport/blob/master/docs/guides/deployment.md) |
| Understand trust, borrowing and destruction | [Safety](https://github.com/yaozh16/traitport/blob/master/docs/safety/README.md) |
| Understand the implementation | [Architecture](https://github.com/yaozh16/traitport/blob/master/docs/architecture/README.md) |
| Build and check changes | [Development](https://github.com/yaozh16/traitport/blob/master/docs/development.md) |
| Run and interpret benchmarks | [Performance](https://github.com/yaozh16/traitport/blob/master/docs/performance/README.md) |

## Credits

TraitPort draws inspiration from these Rust crates.

- [stabby](https://crates.io/crates/stabby)
- [abi_stable](https://crates.io/crates/abi_stable)
- [Fidius](https://crates.io/crates/fidius)
- [dyn-loader](https://crates.io/crates/dyn-loader)

## License

Licensed under [MulanPSL-2.0](https://github.com/yaozh16/traitport/blob/master/LICENSE).
