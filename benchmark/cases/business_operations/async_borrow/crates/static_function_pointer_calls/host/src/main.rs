//! Borrow across suspension through Rust function pointers.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};
struct RequestHandler;
impl RequestHandler {
    fn invoke<'a>(
        &'a self,
        request: &'a [u8],
        context: &'a u64,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = u64> + Send + 'a>> {
        let mut waiting = true;
        Box::pin(std::future::poll_fn(move |cx| {
            if waiting {
                waiting = false;
                cx.waker().wake_by_ref();
                std::task::Poll::Pending
            } else {
                std::task::Poll::Ready(
                    request
                        .iter()
                        .fold(*context, |h, b| h.rotate_left(7) ^ *b as u64),
                )
            }
        }))
    }
}

fn main() {
    let run = Run::from_args();
    let _ = &run.directory;
    let start = Stamp::now();
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = RequestHandler;
    // Resolve each method once and keep the target opaque to the optimizer.
    let invoke = black_box(
        RequestHandler::invoke
            as for<'a> fn(
                &'a RequestHandler,
                &'a [u8],
                &'a u64,
            )
                -> std::pin::Pin<Box<dyn std::future::Future<Output = u64> + Send + 'a>>,
    );
    struct Signal(std::sync::atomic::AtomicBool);
    impl std::task::Wake for Signal {
        fn wake(self: std::sync::Arc<Self>) {
            self.0.store(true, std::sync::atomic::Ordering::Release);
        }
    }
    let signal = std::sync::Arc::new(Signal(false.into()));
    let waker = std::task::Waker::from(signal.clone());
    let preparation = start.elapsed();
    // Retain both input borrows while the boxed future is pending.
    run.measure(loading, preparation, |count| {
        let mut checksum = 0u64;
        for i in 0..count {
            let request = black_box(i.to_le_bytes());
            let context = black_box(i + 19);
            let mut future = invoke(&service, &request, &context);
            let mut cx = std::task::Context::from_waker(&waker);
            assert!(future.as_mut().poll(&mut cx).is_pending());
            assert!(signal.0.swap(false, std::sync::atomic::Ordering::Acquire));
            let std::task::Poll::Ready(result) = future.as_mut().poll(&mut cx) else {
                panic!("missing reply")
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
