# Pooled object ownership

Every provider must remain loaded until the collection releases its states.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.pooled-borrow",version=1)]
trait Item { fn open()->Self; fn read(&self)->u64; }
fn escape() -> ItemPooledCollection<'static> {
    let image=unsafe { Library::open("./plugin.so") }.unwrap();
    let layout=ItemBufferedLayout::try_from(image.module()).unwrap();
    let mut rows=ItemPooledCollection::default();
    rows.open(layout);
    rows
}
```

Exclusive methods require a mutable collection borrow.

```compile_fail,E0596
# fn main() {}
use traitport::interface;
#[interface(id="test.pooled-exclusive",version=1)]
trait Item { fn open()->Self; fn revise(&mut self, value:u64); }
fn revise_shared(rows:&ItemPooledCollection<'_>) { rows.revise(0, 2); }
```

The erased private states keep their thread affinity.

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.pooled-thread",version=1)]
trait Item { fn open()->Self; fn read(&self)->u64; }
fn requires_send<T:Send>() {}
fn check() { requires_send::<ItemPooledCollection<'static>>(); }
```
