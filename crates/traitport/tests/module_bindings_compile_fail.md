# Module binding borrow checks

Prebinding a mutable method on mixed rows retains the exclusive collection borrow.

```compile_fail,E0502
# fn main() {}
use traitport::interface;
#[interface(id="test.mixed-borrow", version=1)]
trait Counter { fn create() -> Self; fn add(&mut self, n: u64); fn value(&self) -> u64; }
fn overlap(mut rows: CounterMixedCollection<'_>) {
    let mut add = rows.bind_add();
    rows.value(0);
    add(0, 1);
}
```

A heap module binding cannot keep calling after its library is closed.

```compile_fail,E0505
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.heap-borrow", version=1)]
trait Counter { fn create() -> Self; fn value(&self) -> u64; }
fn close(library: Library) {
    let module = CounterHeapModule::try_from(library.module()).unwrap();
    let object = module.create();
    let call = module.bind_value(&object).unwrap();
    drop(library);
    call();
}
```

Heap module bindings retain the object borrow even though the allocation address
is copied into the callable.

```compile_fail,E0505
# fn main() {}
use traitport::interface;
#[interface(id="test.heap-borrow", version=1)]
trait Counter { fn create() -> Self; fn value(&self) -> u64; }
fn use_object(module: CounterHeapModule<'_>) {
    let object = module.create();
    let call = module.bind_value(&object).unwrap();
    drop(object);
    call();
}
```

A heap module's exclusive binding prevents overlapping object access.

```compile_fail,E0502
# fn main() {}
use traitport::interface;
#[interface(id="test.heap-borrow", version=1)]
trait Counter { fn create() -> Self; fn add(&mut self, value: u64); fn value(&self) -> u64; }
fn use_object(module: CounterHeapModule<'_>) {
    let mut object = module.create();
    let mut call = module.bind_add(&mut object).unwrap();
    object.value();
    call(1);
}
```

The bound method retains the object borrow.

```compile_fail,E0505
# fn main() {}
use traitport::interface;
#[interface(id="test.borrow", version=1)]
trait Counter { fn create() -> Self; fn value(&self) -> u64; }
fn use_object(module: CounterModule<'_>) {
    let object = module.create();
    let call = module.bind_value(&object).unwrap();
    drop(object);
    call();
}
```

An exclusive method prevents overlapping access.

```compile_fail,E0502
# fn main() {}
use traitport::interface;
#[interface(id="test.borrow", version=1)]
trait Counter { fn create() -> Self; fn add(&mut self, value: u64); fn value(&self) -> u64; }
fn use_object(module: CounterModule<'_>) {
    let mut object = module.create();
    let mut call = module.bind_add(&mut object).unwrap();
    object.value();
    call(1);
}
```

An indexed callable that owns its objects keeps their originating image borrowed.

```compile_fail,E0505
# fn main() {}
use traitport::{interface, Library};
#[interface(id="test.mixed-method-image", version=1)]
trait Counter { fn create() -> Self; fn value(&self) -> u64; }
fn close(image: Library) {
    let module = CounterModule::bind(image.module()).unwrap();
    let call = CounterMixedMethod::value([module.create()]);
    drop(image);
    call(0);
}
```

A slot remains exclusively borrowed until its object is destroyed.

```compile_fail,E0500,E0501
# fn main() {}
use traitport::interface;
#[interface(id="test.slot", version=1)]
trait Rule { fn create() -> Self; fn apply(&self) -> u64; }
fn overlap(slot: &mut RuleSlot<'_>) {
    slot.create(|first| slot.create(|second| first.apply() + second.apply()));
}
```

A bound method cannot escape a slot callback.

```compile_fail
# fn main() {}
use traitport::interface;
#[interface(id="test.slot", version=1)]
trait Rule { fn create() -> Self; fn apply(&self) -> u64; }
fn escape(slot: &mut RuleSlot<'_>) {
    let read = slot.create(|rule| rule.bind_apply());
    read();
}
```

A UTF-8 view retains the borrow of its source text.

```compile_fail,E0515
# fn main() {}
use traitport::__private::Utf8View;
fn escape() -> &'static str {
    let local = String::from("local");
    Utf8View::new(&local).as_str()
}
```
