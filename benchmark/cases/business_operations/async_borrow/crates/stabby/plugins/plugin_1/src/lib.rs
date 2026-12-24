//! Stabby implementation of async borrow.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn invoke<'a>(
        &'a self,
        request: stabby::slice::Slice<'a, u8>,
        context: &'a u64,
    ) -> stabby::future::DynFutureUnsync<'a, u64> {
        let mut waiting = true;
        // Keep the original request and context borrowed until resume or cancellation.
        stabby::boxed::Box::new(std::future::poll_fn(move |cx| {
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
        .into()
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
