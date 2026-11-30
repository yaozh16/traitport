# Scoped reply views

A callback cannot return a slice of a temporary plugin reply.

```compile_fail
#[traitport::interface(id="test.escape.reply",version=1)]
trait Reports {
    #[traitport(view = with_bytes)]
    fn bytes(&self) -> Vec<u8>;
}
fn escape<'a>(reports: &'a ReportsObject<'a>) -> &'a [u8] {
    reports.with_bytes(|view| view)
}
```

A callback can copy a string, but cannot store its temporary reference in the caller.

```compile_fail,E0521
#[traitport::interface(id="test.stash.reply",version=1)]
trait Labels {
    #[traitport(view = with_name)]
    fn name(&self) -> String;
}
fn stash<'a>(labels: &'a LabelsObject<'a>, slot: &mut Option<&'a str>) {
    labels.with_name(|view| *slot = Some(view));
}
```

Each companion has a name distinct from the interface methods and other companions.

```compile_fail
#[traitport::interface(id="test.reply.names",version=1)]
trait Labels {
    #[traitport(view = code)]
    fn name(&self) -> String;
    fn code(&self) -> u8;
}
```

```compile_fail
#[traitport::interface(id="test.reply.companions",version=1)]
trait Labels {
    #[traitport(view = inspect)]
    fn name(&self) -> String;
    #[traitport(view = inspect)]
    fn tag(&self) -> Vec<u8>;
}
```

The borrow from an original plugin allocation ends at the callback boundary.

```compile_fail,E0521
#[traitport::interface(id="test.payload.borrow", version=1)]
trait Tiles {
    #[traitport(view = inspect)]
    fn tile(&self) -> Vec<u8>;
}
fn stash<'a>(tiles: &TilesPayloadObject<'_>, saved: &mut Option<&'a [u8]>) {
    tiles.inspect(|bytes| *saved = Some(bytes));
}
```

The library keeps the receiver private inside a negotiated payload binding.

```compile_fail,E0616
fn receiver<'a, B>(binding: &'a mut traitport::__private::PayloadBinding<'_, B>) -> &'a mut B {
    &mut binding.base
}
```

The typed carrier takes ownership of a valid Rust string.

```compile_fail,E0308
use traitport::__private::StringPayload;
fn bytes(data: Vec<u8>) -> StringPayload { StringPayload::new(data) }
```

Its string borrow cannot outlive the owning carrier.

```compile_fail,E0515
use traitport::__private::StringPayload;
fn escape<'a>(reply: StringPayload) -> &'a str { reply.as_str() }
```
