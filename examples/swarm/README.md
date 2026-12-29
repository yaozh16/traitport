# Drive 65,536 particles with four plugins

![Four groups of particles trace a rotating globe, spiral arms, traveling waves and a moving rosette](swarm.gif)

Each panel contains 16,384 particles. Its position and color come from the
host. Its motion comes from the library selected for that slot.

| Top left | Top right | Bottom left | Bottom right |
| --- | --- | --- | --- |
| [Orbit](orbit/src/lib.rs) | [Spiral](spiral/src/lib.rs) | [Wave](wave/src/lib.rs) | [Bloom](bloom/src/lib.rs) |
| Tilted rings | Three rotating arms | Traveling strands | Six moving petals |

## Run the simulation

From the repository root on Linux, build the host and all four plugins.

```sh
cd examples/swarm
cargo build --release --locked
bin=target/release
"$bin/swarm-host" target/swarm.gif \
  "$bin/libswarm_orbit.so" "$bin/libswarm_spiral.so" \
  "$bin/libswarm_wave.so" "$bin/libswarm_bloom.so"
```

Open `target/swarm.gif`. Swap the first and last library paths and run the
command again. The globe and rosette trade places while the colors stay put.

## Bind once for all four implementations

Each [motion plugin](api/src/lib.rs) turns two initial values into private
particle state. Its `position` method writes two coordinates into a slice
borrowed from the host.

The [host](host/src/main.rs) interleaves the objects by origin. Particles
0, 4 and 8 come from the first plugin, 1, 5 and 9 from the second, and so on.
TraitPort builds one callable for the entire collection.

```rust
let position = MotionMixedMethod::position(particles);
```

Each frame samples all particles at the same phase. The index selects both
the particle state and the implementation.

```rust
let mut xy = [0.; 2];
position(i, phase, &mut xy);
canvas.plot(i % 4, xy);
```

The [renderer](host/src/render.rs) accumulates particle density and encodes
50 frames into a four-second GIF. To measure dispatch separately from drawing,
see the [four-implementation benchmark](../../benchmark/cases/random_object_calls/four_implementations/README.md).
