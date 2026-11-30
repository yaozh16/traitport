A registered object must finish using its callback before a borrowed closure expires.

```compile_fail,E0597
use traitport::{interface, U64Callback, U64Callbacks};
#[interface(id="tests.retained",version=1)]
trait Feed<'a> { fn open(callback: U64Callback<'a>)->Self; fn apply(&self)->u64; }
fn run(module: FeedModule<'_>) {
    U64Callbacks::scope(|source| {
        let registered;
        {
            let value = String::from("quote");
            let callback = || value.len() as u64;
            let callback = |_: u64| callback();
            registered = module.open(source.borrow(&callback));
        }
        registered.apply();
    })
}
# fn main() {}
```

Even a capture-free callback belongs to its code source's scope.

```compile_fail
use traitport::{U64Callbacks, U64Callback};
fn escape() -> U64Callback<'static> {
    U64Callbacks::scope(|source| source.try_inline(|x: u64| x + 1).ok().unwrap())
}
```

A registered object carries the borrow of its provider image.

```compile_fail
use traitport::{interface, U64Callback, U64Callbacks};
#[interface(id="tests.image",version=1)]
trait Feed<'a> { fn open(cb:U64Callback<'a>)->Self; fn apply(&self)->u64; }
fn run(image: traitport::Library) {
    U64Callbacks::scope(|source| {
        let module = FeedModule::try_from(image.module()).unwrap();
        let registered = module.open(source.try_inline(|x: u64| x).ok().unwrap());
        drop(image);
        registered.apply();
    })
}
# fn main() {}
```

A provider receives a callback for a particular registration lifetime.

```compile_fail
use traitport::{interface, U64Callback};
#[interface(id="tests.store",version=1)]
trait Feed<'a> { fn open(cb:U64Callback<'a>)->Self; fn apply(&self)->u64; }
struct Bad { cb: U64Callback<'static> }
impl<'a> Feed<'a> for Bad {
    fn open(cb:U64Callback<'a>)->Self { Self { cb } }
    fn apply(&self)->u64 { self.cb.call(2) }
}
# fn main() {}
```

A callback has a single owner and stays on its thread.

```compile_fail
fn duplicate<T: Copy>() {}
duplicate::<traitport::U64Callback<'static>>();
```

```compile_fail
fn send<T: Send>() {}
send::<traitport::U64Callback<'static>>();
```

```compile_fail
#[traitport::interface(id="tests.send",version=1)]
trait Feed<'a> { fn open(cb:traitport::U64Callback<'a>)->Self; fn apply(&self)->u64; }
fn send<T: Send>() {}
# fn main() {
send::<FeedObject<'static>>();
# }
```

A callback carrying numeric parameters still borrows its handler's scope.

```compile_fail
use traitport::{U64PairCallback, U64PairCallbacks, U64PairHandler};
struct Rule;
impl U64PairHandler for Rule { fn call(a:u64,b:u64,x:u64)->u64 {a^b^x} }
fn escape() -> U64PairCallback<'static> {
    U64PairCallbacks::scope::<Rule,_>(|source| source.bind(1,2))
}
```

A provider object that retains a numeric callback cannot outlive its source.

```compile_fail
use traitport::{interface,U64PairCallback,U64PairCallbacks,U64PairHandler};
#[interface(id="test.numeric-scope",version=1)]
trait Rule<'a> {fn open(cb:U64PairCallback<'a>)->Self;fn price(&self,x:u64)->u64;}
struct Code;
impl U64PairHandler for Code {fn call(a:u64,b:u64,x:u64)->u64 {x^a^b}}
fn escape(m:RuleModule<'static>)->RuleObject<'static>{
    U64PairCallbacks::scope::<Code,_>(|s|m.open(s.bind(3,9)))
}
# fn main() {}
```

A registered numeric callback stays on the registration thread.

```compile_fail,E0277
use traitport::U64PairCallback;
fn require_send<T:Send>() {}
fn check(){require_send::<U64PairCallback<'static>>();}
```

```compile_fail,E0277
use traitport::U64PairCallback;
fn require_sync<T:Sync>() {}
fn check(){require_sync::<U64PairCallback<'static>>();}
```

The interface lifetime also applies to a numeric factory callback.

```compile_fail
use traitport::{interface,U64PairCallback};
#[interface(id="test.numeric-scope",version=1)]
trait Rule<'event> {fn open(cb:U64PairCallback<'static>)->Self;fn price(&self,x:u64)->u64;}
# fn main() {}
```
