# Value binding and owned record contracts

Shared method bindings keep the library borrowed even after the module binding
has been dropped.

```compile_fail,E0505
use traitport::{interface, Library};
#[interface(id = "test.shared-image", version = 1)]
trait Text { fn value(&self) -> String; fn length(&self) -> usize; }
fn close(image: Library) {
    let object = TextModule::bind(image.module()).unwrap().create();
    drop(image);
    let _ = object.value();
}
```

Sharing method metadata does not make opaque provider objects thread-safe.

```compile_fail,E0277
use traitport::interface;
#[interface(id = "test.shared-thread", version = 1)]
trait Text { fn value(&self) -> String; fn length(&self) -> usize; }
fn send(object: TextObject<'static>) {
    std::thread::spawn(move || object.value());
}
```

Moving non-Copy fields out of an owned record must not skip a custom destructor.

```compile_fail,E0283
#[repr(C)]
#[derive(traitport::AbiOwned)]
struct Record { text: traitport::data::String }
impl Drop for Record { fn drop(&mut self) {} }
```

A custom destructor is also forbidden when every field is Copy.

```compile_fail,E0283
#[repr(C)]
#[derive(traitport::AbiOwned)]
struct Record { value: u64 }
impl Drop for Record { fn drop(&mut self) {} }
```

Unit, empty named, and empty tuple records obey the same contract.

```compile_fail,E0283
#[repr(C)]
#[derive(traitport::AbiOwned)]
struct Record;
impl Drop for Record { fn drop(&mut self) {} }
```

```compile_fail,E0283
#[repr(C)]
#[derive(traitport::AbiOwned)]
struct Record {}
impl Drop for Record { fn drop(&mut self) {} }
```

```compile_fail,E0283
#[repr(C)]
#[derive(traitport::AbiOwned)]
struct Record();
impl Drop for Record { fn drop(&mut self) {} }
```

A safe handwritten codec cannot create the native ownership token.

```compile_fail,E0133
use traitport::{AbiValue, NativeType};
struct Record;
impl AbiValue for Record {
    const NATIVE: Option<NativeType<Self>> = Some(NativeType::new(|| "unchecked".into()));
    fn descriptor() -> String { "unchecked".into() }
    fn encode(&self, _: &mut Vec<u8>) {}
    fn decode(_: &mut &[u8]) -> Self { Self }
}
```
