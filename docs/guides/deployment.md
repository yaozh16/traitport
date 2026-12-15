<!-- How do I package a native Linux application? -->

# Deploy a native Linux application

A native deployment contains the host, its plugin libraries and their native
dependencies. The host opens the plugin paths selected by the application.
Build all images for a compatible target ABI and preserve the shared interface
contract when replacing a plugin.

Use an ordinary executable by default. The options below address application
packaging, plugin runtime size and large-allocation policy independently.

## Install an executable and its plugins

From the repository root:

```sh
cargo build --release --locked --manifest-path examples/pricing/Cargo.toml \
  -p price-host -p price-markup -p price-cap
mkdir -p local/pricing
cp examples/pricing/target/release/price-host local/pricing/price-host
cp examples/pricing/target/release/libprice_markup.so local/pricing/markup.so
cp examples/pricing/target/release/libprice_cap.so local/pricing/cap.so
local/pricing/price-host 100 local/pricing/markup.so 7 local/pricing/cap.so 102
```

The host applies the markup and cap rules in order. Install any native
dependencies where the system loader can resolve them. The [usage guide](usage.md#replace-the-plugin) gives the plugin
replacement procedure.

## Align heap method entries on AArch64 Linux

| `TRAITPORT_HEAP_METHOD_ALIGNMENT` | Effect |
| --- | --- |
| `auto` (default) | Load the method entry with a read-only instruction and request 16-byte alignment for the containing code section on 64-bit AArch64 Linux. |
| `on` | Request 16-byte alignment for all generated heap method adapters. |
| `off` | Use the compiler's ordinary code layout. |

The interface macro generates the load for unbound heap object and collection
methods. The plugin call uses the function pointer returned by the load.
Bound methods capture the pointer when the caller creates the binding. Build
the host and plugins with an ordinary `cargo build --release`. The compiler
chooses whether an individual call can become a tail jump.

Override the mode on the command line with
`TRAITPORT_HEAP_METHOD_ALIGNMENT=off cargo build --release` or set the variable
under `[env]` in the workspace config. [Call-site check](../../tools/dispatch/tests/check_sites.py)

## Package the caller as a shared library

Use the repository launcher when the application entry belongs in a shared image.
With the pricing packages built, install the paired files:

```sh
cc -O2 -fPIE -pie tools/launcher.c -ldl -o local/pricing/price-host
cp examples/pricing/target/release/libprice_host.so local/pricing/price-host.so
local/pricing/price-host 100 local/pricing/markup.so 7
```

The launcher loads its resolved executable path plus `.so`, then calls
`int traitport_application_v1(void)`. The entry's return value becomes the process
exit status. Keep the executable and its paired image together. The image stays
loaded until process exit.

This entry runs outside Rust's executable startup and cleanup wrapper. Set any
required process signal policy in the application. Local Rust values still drop
when their scopes end. The pricing image reads process arguments through glibc's
initialization of its Rust runtime.

## Build a plugin with the Linux `no_std` runtime

A plugin using `core` and `alloc` can select TraitPort's libc allocator and aborting
panic handler. In a plugin crate beside the TraitPort checkout, configure:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
traitport = { path = "../TraitPort/crates/traitport", default-features = false, features = ["linux-plugin-runtime"] }

[profile.release]
panic = "abort"
lto = "thin"
strip = "symbols"
```

Adjust the dependency path and put the profile in the workspace root. The shared
interface crate must also use `#![no_std]` and disable TraitPort's default features.
Install the runtime once in the plugin, alongside its implementation and export:

```rust
#![no_std]
extern crate alloc;

traitport::linux_plugin_runtime!();
```

Build the plugin independently with nightly Cargo and the `rust-src`
component. Rebuild `core` and `alloc` with the plugin's abort policy.
Precompiled libraries can otherwise introduce an unresolved
`rust_eh_personality` reference. The linker flag catches unresolved symbols
before the host loads the plugin.

```sh
target=$(rustc -vV | sed -n 's/^host: //p')
RUSTFLAGS="-C link-arg=-Wl,-z,defs" cargo build --release \
    --target "$target" -Zbuild-std=core,alloc
```

The [complex value cases](../../benchmark/cases/complex_value_calls/README.md#measure-the-linux-plugin-runtime-separately)
show how to measure both plugin runtimes with the same host.

The runtime uses `malloc` for ordinary alignment, `posix_memalign` for larger
alignment and `free` for release. Plugin dependencies must support `no_std`.
The host can use `std` and the normal loader.

## Set a large-allocation policy

For large contiguous buffers, add a path dependency on `crates/traitport-pages`.
Read the target's transparent huge-page size:

```sh
cat /sys/kernel/mm/transparent_hugepage/hpage_pmd_size
```

For a target reporting 2,097,152 bytes, install:

```rust
use traitport_pages::HugePageAllocator;

#[global_allocator]
static ALLOCATOR: HugePageAllocator = HugePageAllocator::new(2 * 1024 * 1024);
```

Install the allocator in each image that needs this policy.

- Requests below the threshold use the system allocator. Larger requests and
  requests at the threshold use an aligned mapping with a huge-page hint.
- `.round_up_mappings()` makes the last partial page eligible and can add
  almost one huge page of resident memory per allocation.
- A resize within the same mapping length keeps the address. A failed resize
  preserves the allocation.

## Set ELF alignment for a fixed page size

When every deployment target uses 4,096-byte kernel pages, a plugin linked with
GNU ld can reduce file padding:

```sh
getconf PAGESIZE
cargo rustc --release -p your-plugin -- \
  -C linker=cc \
  -C link-arg=-Wl,-z,max-page-size=4096
```

Check the page size on each target. Keep the default linker layout when the same
image must run on systems with larger kernel pages.
