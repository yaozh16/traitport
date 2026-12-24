//! Keep both borrows live across one wake and a second poll.
mod timing;
use std::hint::black_box;
use timing::{Run, Stamp};

use std::{
    ffi::c_void,
    future::Future,
    marker::PhantomData,
    pin::Pin,
    task::{Context, Poll, Waker},
};

// The task can suspend and retain its two arguments until completion or cancellation.
struct Pending<'a> {
    task: api::Task,
    _borrow: PhantomData<(&'a [u8], &'a u64, &'a libloading::Library)>,
}
impl<'a> Pending<'a> {
    fn start(
        invoke: &'a libloading::Symbol<
            '_,
            unsafe extern "C" fn(*const u8, usize, *const u64) -> api::Task,
        >,
        request: &'a [u8],
        context: &'a u64,
    ) -> Self {
        let task = unsafe { invoke(request.as_ptr(), request.len(), context) };
        Self {
            task,
            _borrow: PhantomData,
        }
    }
}

impl Future for Pending<'_> {
    type Output = u64;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u64> {
        unsafe extern "C" fn wake(pointer: *const c_void) {
            // This poll alone lends the waker to the provider.
            unsafe { &*pointer.cast::<Waker>() }.wake_by_ref();
        }
        let mut value = 0;
        let token = std::ptr::from_ref(cx.waker()).cast();
        // The provider never stores the callback, waker or destination.
        if unsafe { (self.task.poll)(self.task.state, wake, token, &mut value) } {
            Poll::Ready(value)
        } else {
            Poll::Pending
        }
    }
}
impl Drop for Pending<'_> {
    fn drop(&mut self) {
        unsafe { (self.task.release)(self.task.state) };
    }
}

fn main() {
    let run = Run::from_args();
    let start = Stamp::now();
    // Bind the trusted image built for this exact C contract before measuring calls.
    let image = unsafe {
        libloading::Library::new(
            run.directory
                .join("libbusiness_operations_async_borrow_c_abi_shared_library_plugin_1.so"),
        )
    }
    .unwrap();
    let invoke = unsafe {
        image.get::<unsafe extern "C" fn(*const u8, usize, *const u64) -> api::Task>(b"invoke\0")
    }
    .unwrap();

    let loading = start.elapsed();
    let start = Stamp::now();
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
            let mut future = Pending::start(&invoke, &request, &context);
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
