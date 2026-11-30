//! Invoke the host callback between the two plugin-side arithmetic steps.
struct CallbackCaller {
    seed: u64,
    callback: api::Object,
}

impl api::PluginTraitA for CallbackCaller {
    fn call(&self, input: u64) -> u64 {
        let local = input.wrapping_add(self.seed);
        self.callback
            .call(local)
            .rotate_left(3)
            .wrapping_add(self.seed)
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
