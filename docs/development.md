<!-- How do I build and check changes? -->

# Build and check changes

Build the library workspace first, then run the checks for the boundary you
changed. Cargo tests cover generated interfaces and ownership behavior. The
native example checks deployment and replacement. Benchmarks have their own
workspace and dependencies.

Run commands from the repository root with Rust, Cargo and a native C linker.

## Check the library workspace

```sh
cargo test --workspace --release --locked
cargo check -p traitport --no-default-features --locked
```

The workspace contains the core library, macro crate, Linux page allocator,
test host and test plugin. Disabling default features checks use of the
library with `core` and `alloc`.

The standalone Markdown files in `crates/traitport/tests` are executable compile-fail
fixtures for ownership and borrow rules. Run them against a loader-enabled build:

```sh
cargo build --release --locked --target-dir target -p traitport
for fixture in crates/traitport/tests/*_compile_fail.md; do
  rustdoc --edition=2021 --test "$fixture" \
    --extern traitport=target/release/libtraitport.rlib \
    -L dependency=target/release/deps
done
```

## Check the example workspaces

Each [example](../examples/README.md) has its own workspace and lockfile.
Follow the build and run commands in the guide for the example you changed.

- [Graph layout](../examples/layout/README.md) loads three different libraries
  in separate runs of the same host. Compare the node positions in the SVGs.
- [Image filters](../examples/filters/README.md) applies two filters in both
  orders. Swapping the library paths should swap the two output images.
- [Particle motion](../examples/swarm/README.md) runs four plugins together.
  Swapping two paths should exchange the corresponding motion patterns.

## Check native deployment

Follow the [replacement procedure](guides/usage.md#replace-the-plugin) to
run the same graph viewer with a new library at the same path.

Run the [native plugin tests](../tests) with `cargo test -p traitport-test-host`.

The library tests in [crates/traitport/tests](../crates/traitport/tests) cover module
bindings and storage forms. Allocator checks live in
[crates/traitport-pages/tests](../crates/traitport-pages/tests).

## Locate code and documentation

Use the [source map](architecture/code-layout.md) to find implementation ownership.
Use the [document map](architecture/doc-layout.md) to find the document responsible
for a behavior you change. Keep instructions aligned with the executable examples
and keep contract definitions beside the types and adapters that implement them.

The [performance guide](performance/README.md) covers benchmark dependencies,
execution and report interpretation.
