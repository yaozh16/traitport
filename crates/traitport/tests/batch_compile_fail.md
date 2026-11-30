# Scalar batch ownership

A batch owner keeps the provider library borrowed.

```compile_fail,E0515
# fn main() {}
use traitport::{interface, Library};
#[interface(batch,id="test.batch-lifetime",version=1)]
trait Rate {fn open()->Self; fn price(&self,v:u64)->u64;}
fn escape()->RateBatchObject<'static>{
    let image=unsafe{Library::open("./price.so")}.unwrap();
    RateBatchModule::try_from(image.module()).unwrap().open()
}
```

An exclusive business method requires an exclusive borrow for its whole batch.

```compile_fail,E0596
# fn main() {}
use traitport::interface;
#[interface(batch,id="test.batch-exclusive",version=1)]
trait Rate {fn open()->Self;fn set(&mut self,v:u64);}
fn use_shared(object:&RateBatchObject<'_>){object.set(&[7]);}
```

The mutable output column cannot overlap an input column during a call.

```compile_fail,E0502
# fn main() {}
use traitport::interface;
#[interface(batch,id="test.batch-alias",version=1)]
trait Rate {fn open()->Self;fn price(&self,v:u64)->u64;}
fn overlap(object:&RateBatchObject<'_>, values:&mut [u64]){object.price(values,values);}
```
