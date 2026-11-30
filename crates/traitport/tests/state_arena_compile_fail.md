A live object borrows its storage even when its provider does not keep the region token.

```compile_fail,E0505
# fn main() {}
use traitport::{interface,StateArena,StateRegion};
#[interface(id="example.node",version=1)]
trait Node<'a>{fn make(region:StateRegion<'a>)->Self;fn read(&self)->u64;}
fn run(m:NodeModule<'_>){let a=StateArena::new();traitport::StateRegions::scope(|s|{let o=m.make(s.bind(&a));drop(a);o.read();});}
```

The returned object borrows the defining image as well as the storage.

```compile_fail,E0505
# fn main() {}
use traitport::{interface,Library,StateArena,StateRegion};
#[interface(id="example.node",version=1)]
trait Node<'a>{fn make(region:StateRegion<'a>)->Self;fn read(&self)->u64;}
fn run(image:Library){let a=StateArena::new();let m=NodeModule::try_from(image.module()).unwrap();
traitport::StateRegions::scope(|s|{let o=m.make(s.bind(&a));drop(image);o.read();});}
```

A native region and a live graph stay on their owning thread.

```compile_fail,E0277
# fn main() {}
fn send<T:Send>(){} fn check(){send::<traitport::StateRegion<'static>>();}
```

```compile_fail,E0277
# fn main() {}
fn sync<T:Sync>(){} fn check(){sync::<traitport::StateRegion<'static>>();}
```

```compile_fail,E0277
# fn main() {}
#[traitport::interface(id="example.node",version=1)]
trait Node<'a>{fn make(region:traitport::StateRegion<'a>)->Self;fn read(&self)->u64;}
fn send<T:Send>(){} fn check(){send::<NodeObject<'static>>();}
```

One argument selects the storage for the factory result.

```compile_fail
# fn main() {}
#[traitport::interface(id="example.node",version=1)]
trait Node<'a>{fn make(a:traitport::StateRegion<'a>,b:traitport::StateRegion<'a>)->Self;fn read(&self)->u64;}
```

The allocation callback's native code scope must outlive every region it issues.

```compile_fail
# fn main() {}
use traitport::{StateArena,StateRegion,StateRegions};
fn escape(a:&StateArena)->StateRegion<'_>{StateRegions::scope(|source|source.bind(a))}
```
