Shared receiver state is reconstructed for each call. An exclusive method
requires persistent updates and cannot use this representation.

```compile_fail
#[traitport::interface(u64_state, id = "tests.counter", version = 1)]
trait Counter { fn open() -> Self; fn increment(&mut self); }
```

An owning state with a destructor cannot implement the copyable state contract.

```compile_fail
struct Owner(String);
impl traitport::U64State for Owner {
    fn into_u64(self) -> u64 { self.0.len() as u64 }
    fn from_u64(_: u64) -> Self { Self(String::new()) }
}
```

The state handle borrows the supplying image.

```compile_fail
#[traitport::interface(u64_state, id = "tests.lifetime", version = 1)]
trait Rule { fn open() -> Self; fn value(&self) -> u64; }
fn escape(image: &traitport::Library) -> RuleU64Object<'static> {
    RuleU64Module::try_from(image.module()).unwrap().open()
}
```

Erasing the receiver retains its thread affinity.

```compile_fail
#[traitport::interface(u64_state, id = "tests.thread", version = 1)]
trait Rule { fn open() -> Self; fn value(&self) -> u64; }
fn require_send<T: Send>() {}
require_send::<RuleU64Object<'static>>();
```

A bound method keeps borrowing its originating image after its handle is gone.

```compile_fail
#[traitport::interface(u64_state, id = "tests.bound-lifetime", version = 1)]
trait Rule { fn open() -> Self; fn apply(&self, input: u64) -> u64; }
fn escape(image: &traitport::Library) -> impl Fn(u64) -> u64 + 'static {
    RuleU64Module::try_from(image.module()).unwrap().open().bind_apply()
}
```

Binding a method preserves the thread affinity on its factory's state.

```compile_fail
#[traitport::interface(u64_state, id = "tests.bound-send", version = 1)]
trait Rule { fn open() -> Self; fn apply(&self, input: u64) -> u64; }
fn require_send<T: Send>(_: T) {}
fn transfer(object: RuleU64Object<'static>) { require_send(object.bind_apply()); }
```

```compile_fail
#[traitport::interface(u64_state, id = "tests.bound-sync", version = 1)]
trait Rule { fn open() -> Self; fn apply(&self, input: u64) -> u64; }
fn require_sync<T: Sync>(_: T) {}
fn share(object: RuleU64Object<'static>) { require_sync(object.bind_apply()); }
```
