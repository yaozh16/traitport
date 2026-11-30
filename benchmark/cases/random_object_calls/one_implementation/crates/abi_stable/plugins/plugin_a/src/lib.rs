//! Store the plugin objects contiguously and call by state address.
use abi_stable::prefix_type::PrefixTypeTrait;

#[repr(transparent)]
struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}
struct PluginCollection {
    objects: Vec<PluginA>,
}

impl PluginCollection {
    fn new(first_seed: u64, count: u32) -> Self {
        let objects = (0..count)
            .map(|index| PluginA::new(first_seed.wrapping_add(u64::from(index))))
            .collect();
        Self { objects }
    }
}

impl api::PluginTraitA for PluginCollection {
    fn state_base(&self) -> *const () {
        self.objects.as_ptr().cast()
    }

    unsafe fn call(&self, state: *const (), input: u64) -> u64 {
        unsafe { &*state.cast::<PluginA>() }.calculate(input)
    }
}

extern "C" fn create(first_seed: u64, count: u32) -> api::Collection {
    api::PluginTraitA_TO::from_value(
        PluginCollection::new(first_seed, count),
        abi_stable::sabi_trait::TD_Opaque,
    )
}
#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
