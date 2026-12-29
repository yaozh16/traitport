# TraitPort examples

These Linux examples build real Rust shared libraries and a host that loads
them by path. Each directory is an independent Cargo workspace with its own
lockfile and a path dependency on this checkout.

[![One host loads a layered, grid or radial placement plugin at startup. Each plugin produces a different layout of the same service map.](layout/build-and-run.svg)](layout/build-and-run.svg)

## Run an example

Follow the guide in the first column with Rust, Cargo and a native linker.
Only load plugins and native dependencies you trust.

| Example | Shared interface | Host | Implementations |
| --- | --- | --- | --- |
| [Graph layout](layout/README.md) | [Placement](layout/api/src/lib.rs) | [Swap placement algorithms](layout/host/src/main.rs) | [Layered](layout/layered/src/lib.rs), [Grid](layout/grid/src/lib.rs), [Radial](layout/radial/src/lib.rs) |
| [Image filters](filters/README.md) | [ImageFilter](filters/api/src/lib.rs) | [Reorder filters on one buffer](filters/host/src/main.rs) | [Negative](filters/negative/src/lib.rs), [Duotone](filters/duotone/src/lib.rs) |
| [Particle motion](swarm/README.md) | [Motion](swarm/api/src/lib.rs) | [Bind one method across 65,536 particles](swarm/host/src/main.rs) | [Orbit](swarm/orbit/src/lib.rs), [Spiral](swarm/spiral/src/lib.rs), [Wave](swarm/wave/src/lib.rs), [Bloom](swarm/bloom/src/lib.rs) |
