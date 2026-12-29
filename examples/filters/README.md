# Change the order of two image filters

![The same lighthouse with its original colors on the left, a mint negative in the center and a rose negative on the right](output/comparison.jpg)

The host decodes the lighthouse once. Each run starts with a copy of the
original pixels. Both filters in a run edit the **same RGB buffer** in place.

| Original | Negative then duotone | Duotone then negative |
|:---:|:---:|:---:|
| [![Orange sky over a lighthouse](lighthouse.jpg)](lighthouse.jpg) | [![Indigo sun over a mint lighthouse](output/forward.jpg)](output/forward.jpg) | [![Burgundy sun over an ivory lighthouse](output/reverse.jpg)](output/reverse.jpg) |

[Negative](negative/src/lib.rs) inverts each channel.
[Duotone](duotone/src/lib.rs) maps brightness to a color between indigo
and mint. Put negative first to reverse which areas receive the mint
highlights. Put it last to invert the palette itself.

## Try both orders

From the repository root on Linux, run the following commands.

```sh
cd examples/filters
cargo build --release --locked
bin=target/release
"$bin/filters-host" lighthouse.jpg target/prints \
  "$bin/libfilters_negative.so" "$bin/libfilters_duotone.so"
```

Open `target/prints/comparison.jpg`. Its three strips show the input,
`forward.jpg` and `reverse.jpg`. To process your own image, replace
`lighthouse.jpg` with a JPEG or PNG. The host converts it to 8-bit RGB.

## Follow one buffer

The [shared trait](api/src/lib.rs) exposes a mutable slice. Each pixel
occupies three consecutive bytes in red, green, blue order.

```rust
#[traitport::interface(id = "example.rgb-filter", version = 1)]
pub trait ImageFilter {
    fn create() -> Self;
    fn apply(&self, rgb: &mut [u8]);
}
```

The [host](host/src/main.rs) opens both libraries and creates one instance
of each filter. Each borrow ends when the method returns.

```rust
a.apply(forward.as_mut());
b.apply(forward.as_mut());
```

Only the host needs the image codec. Both plugins operate on bytes and
the [preview code](host/src/preview.rs) assembles the three strips after processing.

The lighthouse illustration was generated for this example with OpenAI image generation.
