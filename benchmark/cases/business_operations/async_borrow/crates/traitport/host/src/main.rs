//! Drive a local boxed future through TraitPort's native poll entry.
mod timing;

use std::{
    future::{poll_fn, Future},
    hint::black_box,
    pin::Pin,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    task::{Context, Poll, Wake, Waker},
};
use timing::{Run, Stamp};

struct Signal(AtomicBool);

impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }
}

fn invoke<'a>(
    service: &'a api::OperationObject<'_>,
    request: &'a [u8],
    context: &'a u64,
) -> Pin<Box<dyn Future<Output = u64> + 'a>> {
    // Each future retains the original borrows through cancellation or completion.
    // The image never needs to store a host pointer or a Rust waker.
    let mut state = [0];
    Box::pin(poll_fn(move |cx| {
        if service.poll(request, std::array::from_ref(context), &mut state) {
            Poll::Ready(state[0])
        } else {
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }))
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let path = run
        .directory
        .join("libbusiness_operations_async_borrow_traitport_plugin_1.so");
    // The trusted benchmark image outlives its service and every future.
    let image = unsafe { traitport::Library::open(path) }.unwrap();
    let factory = api::OperationModule::bind(image.module()).unwrap();
    let loading = start.elapsed();

    let start = Stamp::now();
    let service = factory.create();
    let signal = Arc::new(Signal(AtomicBool::new(false)));
    let waker = Waker::from(signal.clone());
    let preparation = start.elapsed();

    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let request = black_box(i.to_le_bytes());
            let context = black_box(i + 19);
            let mut future = invoke(&service, &request, &context);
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
