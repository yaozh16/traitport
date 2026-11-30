# Fixed-stride collection ownership

A provider supplied after reservation stays borrowed until its last object is destroyed.

```compile_fail,E0597
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.strided-library",version=1)]
trait Item { fn open()->Self; fn read(&self)->u64; }
fn use_images(first: &Library) {
    let layout=ItemBufferedLayout::try_from(first.module()).unwrap();
    let mut rows=ItemBufferedLayout::strided(2,&[layout]);
    {
        let second=unsafe { Library::open("./another.so") }.unwrap();
        let other=ItemBufferedLayout::try_from(second.module()).unwrap();
        rows.open(other);
    }
    drop(rows);
}
```

Exclusive methods borrow the collection mutably.

```compile_fail,E0596
# fn main() {}
use traitport::interface;
#[interface(id="test.strided-exclusive",version=1)]
trait Item { fn open()->Self; fn revise(&mut self, v:u64); }
fn revise(rows:&ItemStridedCollection<'_>) { rows.revise(0, 1); }
```

Each object retains its provider's thread affinity.

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.strided-send",version=1)]
trait Item { fn open()->Self; fn read(&self)->u64; }
fn require_send<T:Send>() {}
fn check() { require_send::<ItemStridedCollection<'static>>(); }
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.strided-sync",version=1)]
trait Item { fn open()->Self; fn read(&self)->u64; }
fn require_sync<T:Sync>() {}
fn check() { require_sync::<ItemStridedCollection<'static>>(); }
```

## Indexed fixed-stride collections

A provider supplied after reservation stays borrowed until its last object is destroyed.

```compile_fail,E0597
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.strided-library",version=1)]
trait Item { fn open()->Self; fn read(&self)->u64; }
fn use_images(first: &Library) {
    let layout=ItemBufferedLayout::try_from(first.module()).unwrap();
    let mut rows=ItemBufferedLayout::indexed_strided::<u8>(2,&[layout]);
    {
        let second=unsafe { Library::open("./another.so") }.unwrap();
        let other=ItemBufferedLayout::try_from(second.module()).unwrap();
        rows.open(other);
    }
    drop(rows);
}
```

Exclusive methods borrow the collection mutably.

```compile_fail,E0596
# fn main() {}
use traitport::interface;
#[interface(id="test.strided-exclusive",version=1)]
trait Item { fn open()->Self; fn revise(&mut self, v:u64); }
fn revise(rows:&ItemIndexedStridedCollection<'_>) { rows.revise(0, 1); }
```

Each object retains its provider's thread affinity.

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.strided-send",version=1)]
trait Item { fn open()->Self; fn read(&self)->u64; }
fn require_send<T:Send>() {}
fn check() { require_send::<ItemIndexedStridedCollection<'static>>(); }
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.strided-sync",version=1)]
trait Item { fn open()->Self; fn read(&self)->u64; }
fn require_sync<T:Sync>() {}
fn check() { require_sync::<ItemIndexedStridedCollection<'static>>(); }
```
