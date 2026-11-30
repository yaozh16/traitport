# Calls through host callbacks

Call a target plugin through a callback into the host.

| Variant | Timed workload |
| --- | --- |
| [single](single/README.md) | Repeated plugin-to-plugin calls through a single host callback |
| [branching](branching/README.md) | Repeated plugin-to-plugin calls through branching host callbacks |

Each framework uses its public callback abstraction for the return into the
host. The comparison keeps the arithmetic, target selection and number of calls
fixed. Callback registration, allocation and destruction occur outside the timed
loop.

| Implementation | Host callback contract | Registration and invocation |
| --- | --- | --- |
| TraitPort | `U64Callback<'event>` | `U64Callbacks::scope` and `borrow`, then `U64Callback::call` |
| abi_stable | `#[sabi_trait] HostCallback` | `HostCallback_TO::from_value` owns the routing closure, then `invoke` dispatches through its generated table |
| Stabby | `closure::Call1<u64, u64>` | A Stabby boxed dynamic closure owns the routing closure, then `Call1Dyn::call` dispatches it |
| dyn-loader | `SafeArcDyn<dyn PluginTraitA>` | A host trait implementation owns the targets and is passed to the caller through `Object` |
| Fidius | `#[host_interface] HostCallback` | `HostCallbackBinding::bind_plugin` registers the host object, then `HostCallbackClient::invoke` calls it |
| Wasmtime | Host function registered in `Linker` | `func_wrap` supplies the imported callback and invokes the target through `TypedFunc::call` |
| C ABI shared library | Function pointer and context | The host passes an explicit callback entry and context to the caller |
| Static controls | Function pointer and context | The callback is fixed while caller and target dispatch use direct methods, function pointers or Rust trait objects |

TraitPort borrows the closure and its target objects for the registration scope.
The abi_stable, Stabby and dyn-loader callbacks own their target handles. Fidius
registers an `Arc` host object. Wasmtime keeps the target functions and handles
in its host closure and store. These are the framework representations included
in the measured call paths.
