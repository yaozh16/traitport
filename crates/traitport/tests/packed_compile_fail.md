# Packed collection ownership

A packed collection keeps its provider library borrowed.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library};
#[interface(id = "test.packed-borrow", version = 1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; }
fn escape() -> ItemPackedCollection<'static> {
    let library = unsafe { Library::open("./plugin.so") }.unwrap();
    ItemPackedModule::try_from(library.module()).unwrap().collection(4)
}
```

The owner cannot close a library before the collection's last use.

```compile_fail,E0505
# fn main() {}
use traitport::{interface, Library};
#[interface(id = "test.packed-borrow", version = 1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; }
fn close(library: Library) {
    let mut collection = ItemPackedModule::try_from(library.module()).unwrap().collection(4);
    drop(library);
    collection.create();
}
```

Erased private state is not assumed to support cross-thread ownership or access.

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id = "test.packed-borrow", version = 1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; }
fn require_send<T: Send>() {}
fn check() { require_send::<ItemPackedCollection<'static>>(); }
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id = "test.packed-borrow", version = 1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; }
fn require_sync<T: Sync>() {}
fn check() { require_sync::<ItemPackedCollection<'static>>(); }
```

An indexed accessor keeps its collection alive until its last call.

```compile_fail,E0505
# fn main() {}
use traitport::interface;
#[interface(id = "test.packed-borrow", version = 1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; }
fn close(module: ItemPackedModule<'_>) {
    let mut items = module.collection(1);
    let index = items.create();
    let value = module.bind_value(&items).unwrap();
    drop(items);
    value(index);
}
```

A bound mutating method keeps exclusive access to all rows in its collection.

```compile_fail,E0499
# fn main() {}
use traitport::interface;
#[interface(id = "test.packed-borrow", version = 1)]
trait Item { fn create() -> Self; fn tick(&mut self); }
fn overlap(module: ItemPackedModule<'_>) {
    let mut items = module.collection(1);
    let index = items.create();
    let mut tick = module.bind_tick(&mut items).unwrap();
    items.tick(index);
    tick(index);
}
```
