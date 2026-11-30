//! Store the plugin objects contiguously and call by state address.
use api::{__fidius_PluginTraitA, CollectionConfig, PluginTraitA};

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
    fn configure((first_seed, count): CollectionConfig) -> Self {
        let objects = (0..count)
            .map(|index| PluginA::new(first_seed.wrapping_add(u64::from(index))))
            .collect();
        Self { objects }
    }
}

#[fidius::plugin_impl(PluginTraitA, config = CollectionConfig)]
impl PluginTraitA for PluginCollection {
    fn state_base(&self) -> u64 {
        self.objects.as_ptr().addr() as u64
    }

    fn call(&self, state: u64, input: u64) -> u64 {
        let base = self.objects.as_ptr();
        let address = usize::try_from(state).unwrap();
        let offset = address.wrapping_sub(base.addr());
        // Fidius decodes the address as an integer. Validate that it identifies a
        // complete object before restoring the pointer from the collection base.
        assert!(offset < size_of_val(self.objects.as_slice()));
        assert!(offset.is_multiple_of(size_of::<PluginA>()));
        unsafe { &*base.with_addr(address) }.calculate(input)
    }
}

fidius::fidius_plugin_registry!();
