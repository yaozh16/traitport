//! Typed Fidius contract for async borrow.

#[fidius::plugin_interface(version = 1, buffer = PluginAllocated)]
pub trait Operation: Send + Sync {
    fn poll_request(&self, input: Option<([u8; 8], u64)>) -> Option<u64>;
}

#[cfg(feature = "host")]
mod binding {
    use super::*;
    use fidius::{BufferStrategyKind, LoadedPlugin, PluginHandle};
    use fidius_host::loader::{load_library, validate_against_interface};

    pub fn load(path: &std::path::Path) -> LoadedPlugin {
        // Bind the only plugin registered by this case's native library.
        let mut image = load_library(path).unwrap();
        let plugin = image.plugins.pop().expect("benchmark plugin");
        validate_against_interface(
            &plugin,
            Some(__fidius_Operation::Operation_INTERFACE_HASH),
            Some(BufferStrategyKind::PluginAllocated),
        )
        .unwrap();
        plugin
    }

    pub fn create(plugin: LoadedPlugin) -> OperationClient {
        OperationClient::from_handle(PluginHandle::from_loaded(plugin))
    }
}

#[cfg(feature = "host")]
pub use binding::{create, load};

#[cfg(feature = "host")]
impl OperationClient {
    /// Keep the actual borrows in the client future across suspension.
    /// Fidius methods are synchronous, so only the resume call sends the payload.
    pub fn invoke<'a>(
        &'a self,
        request: &'a [u8; 8],
        context: &'a u64,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = u64> + Send + 'a>> {
        let mut resume = false;
        Box::pin(std::future::poll_fn(move |cx| {
            let input = resume.then(|| (*request, *context));
            match self.poll_request(&input).unwrap() {
                Some(value) => std::task::Poll::Ready(value),
                None => {
                    resume = true;
                    cx.waker().wake_by_ref();
                    std::task::Poll::Pending
                }
            }
        }))
    }
}
