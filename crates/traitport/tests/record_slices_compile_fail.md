# Record slice contracts

An ordinary Rust-layout record requires an explicit C representation.

```compile_fail
#[derive(Clone, Copy, traitport::AbiRecord)]
struct Row(u32);
```

Packed fields cannot be borrowed at their natural alignment.

```compile_fail
#[repr(C, packed)]
#[derive(Clone, Copy, traitport::AbiRecord)]
struct Row(u8, u64);
```

A handwritten safe codec cannot authorize borrowing a pointer or a reference.

```compile_fail,E0277
#[derive(Clone, Copy)]
struct Text(&'static str);
impl traitport::AbiValue for Text {
    fn descriptor() -> String { u64::descriptor() }
    fn encode(&self, _: &mut Vec<u8>) {}
    fn decode(_: &mut &[u8]) -> Self { Text("") }
}
#[repr(C)]
#[derive(Clone, Copy, traitport::AbiRecord)]
struct Row(Text);
```

A plugin that stores an input slice beyond the call fails the borrow check.

```compile_fail
#[repr(C)]
#[derive(Clone, Copy, traitport::AbiRecord)]
struct Row(u32);
#[traitport::interface(id="test.escape", version=1)]
trait Reader { fn read(&mut self, #[traitport(borrow)] rows: &[Row]); }
struct Cache(&'static [Row]);
impl Reader for Cache {
    fn read(&mut self, rows: &[Row]) { self.0 = rows; }
}
```
