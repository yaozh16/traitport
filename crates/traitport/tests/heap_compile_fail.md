# Heap object ownership compile checks

An object cannot outlive its library.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library};
#[interface(id = "test.heap", version = 1)]
trait Counter { fn create() -> Self; fn add(&mut self, n: u64); fn total(&self) -> u64; }
fn escape() -> CounterHeapObject<'static> {
    let library = unsafe { Library::open("./plugin.so") }.unwrap();
    CounterHeapModule::try_from(library.module()).unwrap().create()
}
```

A bound method keeps its owner borrowed.

```compile_fail,E0505
# fn main() {}
use traitport::{interface, Library};
#[interface(id = "test.heap", version = 1)]
trait Counter { fn create() -> Self; fn add(&mut self, n: u64); fn total(&self) -> u64; }
fn close(library: &Library) {
    let object = CounterHeapModule::try_from(library.module()).unwrap().create();
    let total = object.bind_total();
    drop(object);
    total();
}
```

A bound mutable method excludes other mutable access.

```compile_fail,E0499
# fn main() {}
use traitport::{interface, Library};
#[interface(id = "test.heap", version = 1)]
trait Counter { fn create() -> Self; fn add(&mut self, n: u64); fn total(&self) -> u64; }
fn overlap(library: &Library) {
    let mut object = CounterHeapModule::try_from(library.module()).unwrap().create();
    let mut add = object.bind_add();
    object.add(1);
    add(2);
}
```

Erased objects do not automatically become thread-safe.

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id = "test.heap", version = 1)]
trait Counter { fn create() -> Self; fn add(&mut self, n: u64); fn total(&self) -> u64; }
fn requires_send<T: Send>() {}
fn check() { requires_send::<CounterHeapObject<'static>>(); }
```

Buffered owners also retain their libraries and method borrows.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.buffer-borrow",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn escape()->ItemBufferedObject<'static,8> {
    let library=unsafe{Library::open("./plugin.so")}.unwrap();
    ItemBufferedModule::<8>::try_from(library.module()).unwrap().create()
}
```

```compile_fail,E0505
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.buffer-borrow",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn move_owner(library:&Library) {
    let object=ItemBufferedModule::<8>::try_from(library.module()).unwrap().create();
    let call=object.bind_value();
    drop(object);
    call();
}
```

```compile_fail,E0499
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.buffer-borrow",version=1)]
trait Item {fn create()->Self;fn add(&mut self,value:u64);}
fn overlap(library:&Library) {
    let mut object=ItemBufferedModule::<8>::try_from(library.module()).unwrap().create();
    let mut call=object.bind_add();
    object.add(1);
    call(2);
}
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.buffer-borrow",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn require_send<T:Send>() {}
fn check() { require_send::<ItemBufferedObject<'static,8>>(); }
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.buffer-borrow",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn require_sync<T:Sync>() {}
fn check() { require_sync::<ItemBufferedObject<'static,8>>(); }
```

Buffered collections retain the libraries of every inserted object.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.buffered-collection",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn escape()->ItemBufferedCollection<'static,8> {
    let library=unsafe{Library::open("./plugin.so")}.unwrap();
    let module=ItemBufferedModule::<8>::try_from(library.module()).unwrap();
    let mut values=ItemBufferedCollection::with_capacity(0);
    values.push(module.create());
    values
}
```

Shared access to a collection excludes its mutable methods.

```compile_fail,E0596
# fn main() {}
use traitport::interface;
#[interface(id="test.buffered-collection",version=1)]
trait Item {fn create()->Self;fn add(&mut self,n:u64);}
fn change(values:&ItemBufferedCollection<'_,8>) {values.add(0,1);}
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.buffered-collection",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn require_send<T:Send>() {}
fn check() { require_send::<ItemBufferedCollection<'static,8>>(); }
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.buffered-collection",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn require_sync<T:Sync>() {}
fn check() { require_sync::<ItemBufferedCollection<'static,8>>(); }
```

Tagged collections retain the libraries of every inserted object.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.buffered-collection",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn escape()->ItemTaggedCollection<'static,8> {
    let library=unsafe{Library::open("./plugin.so")}.unwrap();
    let module=ItemBufferedModule::<8>::try_from(library.module()).unwrap();
    let mut values=ItemTaggedCollection::with_capacity(0);
    values.try_push(module.create()).ok().unwrap();
    values
}
```

Shared access to a collection excludes its mutable methods.

```compile_fail,E0596
# fn main() {}
use traitport::interface;
#[interface(id="test.buffered-collection",version=1)]
trait Item {fn create()->Self;fn add(&mut self,n:u64);}
fn change(values:&ItemTaggedCollection<'_,8>) {values.add(0,1);}
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.buffered-collection",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn require_send<T:Send>() {}
fn check() { require_send::<ItemTaggedCollection<'static,8>>(); }
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.buffered-collection",version=1)]
trait Item {fn create()->Self;fn value(&self)->u64;}
fn require_sync<T:Sync>() {}
fn check() { require_sync::<ItemTaggedCollection<'static,8>>(); }
```

Dispatch index implementations are sealed to preserve reversible table indexing.

```compile_fail,E0277
# fn main() {}
#[derive(Clone,Copy)]
struct WrongIndex;
impl traitport::DispatchIndex for WrongIndex {
    fn encode(_:usize)->Option<Self> {Some(Self)}
    fn decode(self)->usize {0}
}
```

A named-origin binding retains its rows until its last call.

```compile_fail,E0505
# fn main() {}
use traitport::interface;
#[interface(id="test.named-rows",version=1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; }
fn close(module: ItemBufferedModule<'_, 1>) {
    let mut rows = ItemTaggedCollection::<1>::with_capacity(1);
    rows.try_push(module.create()).ok().unwrap();
    let get = ItemTaggedDispatch::value(&rows, traitport::origins![module]).unwrap();
    drop(rows);
    get(0);
}
```

A mutating binding excludes all other access to those rows.

```compile_fail,E0499
# fn main() {}
use traitport::interface;
#[interface(id="test.named-rows",version=1)]
trait Item { fn create() -> Self; fn update(&mut self); }
fn overlap(module: ItemBufferedModule<'_, 1>) {
    let mut rows = ItemTaggedCollection::<1>::with_capacity(1);
    rows.try_push(module.create()).ok().unwrap();
    let mut call = ItemTaggedDispatch::update(&mut rows, traitport::origins![module]).unwrap();
    rows.update(0);
    call(0);
}
```

The framework controls how an origin ordinal selects its module.

```compile_fail,E0277
# fn main() {}
struct Unchecked;
impl traitport::Origins<u8> for Unchecked {}
```

A runtime vector of modules preserves the exclusive row borrow for a mutable method.

```compile_fail,E0502
# fn main() {}
use traitport::interface;
#[interface(id="test.indexed-rows",version=1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; fn update(&mut self); }
fn overlap(module: ItemBufferedModule<'_, 1>) {
    let mut rows = ItemTaggedCollection::<1>::with_capacity(1);
    rows.try_push(module.create()).ok().unwrap();
    let mut update = ItemTaggedDispatch::update(&mut rows, vec![module]).unwrap();
    rows.value(0);
    update(0);
}
```

A buffered layout borrows the image that supplied its placement tables.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.buffer-layout",version=1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; }
fn escape(image: Library) -> ItemBufferedLayout<'static> {
    ItemBufferedLayout::try_from(image.module()).unwrap()
}
```

An owning callable retains the image that implements the method and destroys its state.

```compile_fail,E0597
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.owned-method",version=1)]
trait Item { fn create() -> Self; fn read(&self) -> u64; }
fn escape(image: Library) -> impl Fn() -> u64 {
    let object = ItemBufferedModule::<3>::try_from(image.module()).unwrap().create();
    ItemBufferedMethod::read(object)
}
```

An owning mutable method requires exclusive access to the callable.

```compile_fail,E0596
# fn main() {}
use traitport::interface;
#[interface(id="test.owned-method",version=1)]
trait Item { fn create() -> Self; fn update(&mut self); }
fn shared(object: ItemBufferedObject<'_, 1>) {
    let call = ItemBufferedMethod::update(object);
    call();
}
```

Moving the method into a callable keeps the buffered object's thread restrictions.

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.owned-method",version=1)]
trait Item { fn create() -> Self; fn read(&self) -> u64; }
fn transfer(object: ItemBufferedObject<'static, 1>) {
    fn requires_send<T: Send>(_: T) {}
    requires_send(ItemBufferedMethod::read(object));
}
```

A shared cyclic binding keeps the checked rows borrowed through its last call.

```compile_fail,E0502
# fn main() {}
use traitport::interface;
#[interface(id="test.cyclic-borrow",version=1)]
trait Item { fn create() -> Self; fn value(&self) -> u64; }
fn append(module: ItemBufferedModule<'_, 1>) {
    let mut rows = ItemTaggedCollection::<1>::with_capacity(1);
    let read = ItemCyclicDispatch::value(&rows, [module]).unwrap();
    let _ = rows.try_push(module.create());
    read(0);
}
```

An exclusive cyclic binding keeps other row access from overlapping a mutation.

```compile_fail,E0502
# fn main() {}
use traitport::interface;
#[interface(id="test.cyclic-borrow",version=1)]
trait Item { fn create() -> Self; fn update(&mut self); fn value(&self) -> u64; }
fn call<'lib>(module: ItemBufferedModule<'lib, 1>, mut rows: ItemTaggedCollection<'lib, 1>) {
    let mut update = ItemCyclicDispatch::update(&mut rows, [module]).unwrap();
    rows.value(0);
    update(0);
}
```

A heap collection borrows its providers while it owns their objects.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library, ObjectStore};
#[interface(id = "test.heap-rows", version = 1)]
trait Rule { fn new() -> Self; fn value(&self) -> usize; }
fn escape(lib: Library) -> RuleHeapCollection<'static> {
    let provider = RuleHeapModule::try_from(lib.module()).unwrap();
    let mut rows = RuleHeapCollection::with_capacity(1);
    rows.try_push(provider.new()).ok().unwrap();
    rows
}
```

A heap collection preserves the thread restrictions of its objects.

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id = "test.heap-rows", version = 1)]
trait Rule { fn new() -> Self; fn value(&self) -> usize; }
fn requires_send<T: Send>() {}
fn check() { requires_send::<RuleHeapCollection<'static>>(); }
```

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id = "test.heap-rows", version = 1)]
trait Rule { fn new() -> Self; fn value(&self) -> usize; }
fn requires_sync<T: Sync>() {}
fn check() { requires_sync::<RuleHeapCollection<'static>>(); }
```

A shared heap method binding retains the existing row indices for its lifetime.

```compile_fail,E0502
# fn main() {}
use traitport::{interface, ObjectStore};
#[interface(id="test.heap-bind",version=1)]
trait Item { fn create() -> Self; fn get(&self) -> u64; }
fn append<'a>(m: ItemHeapModule<'a>, mut rows: ItemHeapCollection<'a>) {
    let get = rows.bind_get();
    let _ = rows.try_push(m.create());
    get(0);
}
```

An exclusive binding prevents a concurrent read of the same collection.

```compile_fail,E0502
# fn main() {}
use traitport::interface;
#[interface(id="test.heap-bind",version=1)]
trait Item { fn new() -> Self; fn get(&self) -> u64; fn add(&mut self,v:u64); }
fn overlap(mut rows: ItemHeapCollection<'_>) {
    let mut add = rows.bind_add();
    rows.get(0);
    add(0,1);
}
```

A bound heap method borrows its collection.

```compile_fail,E0597
# fn main() {}
use traitport::interface;
#[interface(id="test.heap-bind",version=1)]
trait Item { fn new() -> Self; fn get(&self) -> u64; }
fn escape(rows: ItemHeapCollection<'static>) -> impl Fn(usize)->u64 {
    rows.bind_get()
}
```

A shared binding retains the erased owners' thread restrictions.

```compile_fail,E0277
# fn main() {}
use traitport::interface;
#[interface(id="test.heap-bind",version=1)]
trait Item { fn create() -> Self; fn get(&self)->u64; }
fn requires_send<T: Send>(_: T) {}
fn transfer(rows: ItemHeapCollection<'_>) { requires_send(rows.bind_get()); }
```
