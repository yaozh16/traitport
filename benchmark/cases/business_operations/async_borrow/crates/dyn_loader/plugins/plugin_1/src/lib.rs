use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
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
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Service::default())))
}
