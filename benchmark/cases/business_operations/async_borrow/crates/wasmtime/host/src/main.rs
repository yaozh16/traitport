//! Keep request, context and a Wasm service borrowed across a pending poll.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
use wasmtime::{Caller, Engine, Linker, Module, Store};

use std::future::{poll_fn, Future};
use std::pin::Pin;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::task::{Context, Poll, Wake, Waker};
use wasmtime::TypedFunc;

struct Signal(AtomicBool);
impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }
}

struct Service {
    store: Store<Option<Waker>>,
    suspend: TypedFunc<(), ()>,
    resume: TypedFunc<(u64, u64), u64>,
}
impl Service {
    fn invoke<'a>(
        &'a mut self,
        request: &'a [u8; 8],
        context: &'a u64,
    ) -> Pin<Box<dyn Future<Output = u64> + Send + 'a>> {
        let mut waiting = true;
        Box::pin(poll_fn(move |cx| {
            if waiting {
                waiting = false;
                // Only the waker enters the store. No borrowed data is saved in guest memory.
                *self.store.data_mut() = Some(cx.waker().clone());
                self.suspend.call(&mut self.store, ()).unwrap();
                *self.store.data_mut() = None;
                Poll::Pending
            } else {
                let arguments = (u64::from_le_bytes(*request), *context);
                Poll::Ready(self.resume.call(&mut self.store, arguments).unwrap())
            }
        }))
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let engine = Engine::default();
    let module = Module::from_file(
        &engine,
        run.directory
            .join("business_operations_async_borrow_wasmtime_plugin_1.wasm"),
    )
    .unwrap();
    let mut store = Store::new(&engine, None::<Waker>);
    let mut linker = Linker::new(&engine);
    linker
        .func_wrap("host", "wake", |caller: Caller<'_, Option<Waker>>| {
            caller.data().as_ref().unwrap().wake_by_ref();
        })
        .unwrap();
    let instance = linker.instantiate(&mut store, &module).unwrap();
    let suspend = instance
        .get_typed_func::<(), ()>(&mut store, "suspend")
        .unwrap();
    let resume = instance
        .get_typed_func::<(u64, u64), u64>(&mut store, "resume")
        .unwrap();

    let loading = start.elapsed();

    let start = Stamp::now();
    let mut service = Service {
        store,
        suspend,
        resume,
    };
    let signal = Arc::new(Signal(false.into()));
    let waker = Waker::from(signal.clone());
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let request = black_box(i.to_le_bytes());
            let context = black_box(i + 19);
            let mut future = service.invoke(&request, &context);
            let mut cx = Context::from_waker(&waker);
            assert!(future.as_mut().poll(&mut cx).is_pending());
            assert!(signal.0.swap(false, Ordering::Acquire));
            let Poll::Ready(result) = future.as_mut().poll(&mut cx) else {
                panic!("missing reply")
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
