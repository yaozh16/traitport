A live operations object keeps its provider image borrowed.

```compile_fail,E0505
# fn main() {}
use traitport::{interface,Library};
#[interface(id="example.operations",version=1)]
trait Counter{fn new()->Self;fn read(&self)->u64;#[operation] fn twice(&self)->u64{self.read()*2}}
fn close(image:Library){
    let object=CounterOperationsModule::try_from(image.module()).unwrap().new();
    drop(image);object.twice();
}
```

An exclusive bound method retains the mutable borrow across later calls.

```compile_fail,E0499
# fn main() {}
#[traitport::interface(id="example.operations",version=1)]
trait Counter{fn new()->Self;fn add(&mut self,x:u64);#[operation] fn twice(&mut self){self.add(2);}}
fn update(mut o:CounterOperationsObject<'_>){let mut add=o.bind_add();o.twice();add(1);}
```
