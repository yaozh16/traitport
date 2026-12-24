//! Borrow request and context for one boxed future. Wake once, poll again, and consume the result. Single-thread executor, no network.
mod timing;
use api::OperationDyn;
use std::future::Future;
use std::hint::black_box;
use timing::{Run, Stamp};
fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Load a trusted case-specific cdylib and check its factory signature.
    let factory = unsafe {
        api::load(
            &run.directory
                .join("libbusiness_operations_async_borrow_stabby_plugin_1.so"),
        )
    };
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = factory();
    struct Signal(std::sync::atomic::AtomicBool);
    impl std::task::Wake for Signal {
        fn wake(self: std::sync::Arc<Self>) {
            self.0.store(true, std::sync::atomic::Ordering::Release);
        }
    }
    let signal = std::sync::Arc::new(Signal(false.into()));
    let waker = std::task::Waker::from(signal.clone());
    let preparation = start.elapsed();
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let request = black_box(i.to_le_bytes());
            let context = black_box(i + 19);
            let mut future = service.invoke(request.as_slice().into(), &context);
            let mut cx = std::task::Context::from_waker(&waker);
            assert!(std::pin::Pin::new(&mut future).poll(&mut cx).is_pending());
            assert!(signal.0.swap(false, std::sync::atomic::Ordering::Acquire));
            let std::task::Poll::Ready(result) = std::pin::Pin::new(&mut future).poll(&mut cx)
            else {
                panic!("missing reply")
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
