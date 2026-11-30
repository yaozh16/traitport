A callback cannot keep a reference to a string supplied by a plugin.

```compile_fail,E0521
let mut stored: Option<&str> = None;
let mut keep = |s: &str| stored = Some(s);
let _visitor = traitport::TextVisitor::new(&mut keep);
```

A plugin cannot retain a visitor beyond the call.

```compile_fail
struct Store(Option<traitport::TextVisitor<'static>>);
fn keep(store: &mut Store, visitor: traitport::TextVisitor<'_>) {
    store.0 = Some(visitor);
}
```

Two live visitors cannot share the same mutable closure.

```compile_fail,E0499
let mut f = |_: &str| ();
let mut first = traitport::TextVisitor::new(&mut f);
let mut second = traitport::TextVisitor::new(&mut f);
first.visit("a");
second.visit("b");
```

Moving the visitor consumes the original handle.

```compile_fail,E0382
fn duplicate<'a>(v: traitport::TextVisitor<'a>) -> (traitport::TextVisitor<'a>, traitport::TextVisitor<'a>) {
    (v, v)
}
```

A borrowed visitor cannot call a host closure on another thread.

```compile_fail,E0277
fn send(v: traitport::TextVisitor<'_>) {
    std::thread::scope(|s| { s.spawn(move || drop(v)); });
}
```

The callback context cannot be shared across threads.

```compile_fail,E0277
fn shared<T: Sync>() {}
shared::<traitport::TextVisitor<'static>>();
```

A native interface cannot request a callback with a static lifetime.

```compile_fail
#[traitport::interface(id = "test.static-visitor", version = 1)]
trait Catalog {
    fn open() -> Self;
    fn visit(&self, callback: traitport::TextVisitor<'static>);
}
```
