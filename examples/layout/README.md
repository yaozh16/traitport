# Swap the layout algorithm in a graph viewer

The host draws one service map. Each plugin places the same ten nodes.
The host keeps the links, colors and icons and uses [topolayout](https://github.com/yaozh16/topolayout)
to route the edges and draw the SVG.

[![The host and three plugins share Placement. Each plugin compiles to a separate .so that changes how the same executable draws the map.](build-and-run.svg)](build-and-run.svg)

Cargo builds [the host](host/src/main.rs) as an executable. The
[layered](layered/src/lib.rs), [grid](grid/src/lib.rs) and
[radial](radial/src/lib.rs) crates each use `crate-type = ["cdylib"]`
to build an independent shared library on Linux.

## Try all three plugins

From the repository root on Linux, build once and run the same executable three times.

```sh
cd examples/layout
cargo build --release --locked
bin=target/release
"$bin/layout-host" "$bin/liblayout_layered.so" target/layered.svg
"$bin/layout-host" "$bin/liblayout_grid.so" target/grid.svg
"$bin/layout-host" "$bin/liblayout_radial.so" target/radial.svg
```

Open the three SVGs in a browser. Follow the green links from Web to Cache
and Pages as you compare the layouts.

## Where the plugin boundary sits

The [shared crate](api/src/lib.rs) defines the tree, node positions and one method.

```rust
#[traitport::interface(id = "example.tree-placement", version = 1)]
pub trait Placement {
    fn place(&self, tree: &Tree) -> Vec<Position>;
}
```

The [host adapter](host/src/main.rs) translates topolayout's node dimensions
and edges into a tree rooted at node zero. The plugin borrows the tree and
returns an owned vector of top-left coordinates, one per node in input order.
The host drops the plugin object and library handle before writing the SVG.

To try another arrangement, copy the [grid implementation](grid/src/lib.rs),
give the crate a new name and add it to the [workspace](Cargo.toml). Build
just that package and give its library path to `layout-host`. The
[service map](host/src/diagram.rs) stays in the host.
