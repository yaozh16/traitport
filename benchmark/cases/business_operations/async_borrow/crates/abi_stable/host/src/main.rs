//! Keep both borrows live across one wake and a second poll.
use abi_stable::std_types::{RNone, RSome};
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};

// Lend the current waker to the provider only for the duration of this poll.
struct Pending<'a>(api::Task<'a>);
impl Future for Pending<'_> {
    type Output = u64;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u64> {
        let wake = api::Notify_TO::from_ptr(cx.waker(), abi_stable::sabi_trait::TD_Opaque);
        match self.0.poll_once(wake) {
            RSome(value) => Poll::Ready(value),
            RNone => Poll::Pending,
        }
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    let factory = api::load(
        &run.directory
            .join("libbusiness_operations_async_borrow_abi_stable_plugin_1.so"),
    );
    let loading = start.elapsed();
    let start = Stamp::now();
    let service = (factory.create())();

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
            let mut future = Pending(service.invoke(request.as_slice().into(), &context));
            let mut cx = std::task::Context::from_waker(&waker);
            assert!(Pin::new(&mut future).poll(&mut cx).is_pending());
            assert!(signal.0.swap(false, std::sync::atomic::Ordering::Acquire));
            let std::task::Poll::Ready(result) = Pin::new(&mut future).poll(&mut cx) else {
                panic!("missing reply")
            };
            checksum = checksum.rotate_left(7).wrapping_add(black_box(result));
        }
        checksum
    });
}
