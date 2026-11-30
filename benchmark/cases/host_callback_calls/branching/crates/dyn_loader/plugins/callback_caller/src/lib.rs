//! Invoke the host callback through the registered trait object.
#[path = "../../../../../caller.rs"]
mod caller;
struct CallbackCaller {
    seed: u64,
    callback: api::Object,
}

impl api::PluginTraitA for CallbackCaller {
    fn call(&self, input: u64) -> u64 {
        caller::call_callbacks(self.seed, input, |input| self.callback.call(input))
    }
}

#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|seed, callback| {
        api::Object::new(CallbackCaller {
            seed,
            callback: callback.expect("caller needs the host callback"),
        })
    }))
}
