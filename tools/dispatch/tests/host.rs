//! Check each return value against the expected plugin call count across both branches.
use dispatch_api::{Library, RelayModule, StepHeapModule, U64Callbacks};
use dispatch_sites::{always_adjust, conditional, conditional_product, forward};

fn main() {
    let mut paths = std::env::args_os().skip(1);
    let plugin = unsafe { Library::open(paths.next().unwrap()) }.unwrap();
    let module = StepHeapModule::try_from(plugin.module()).unwrap();
    let object = module.create();
    let mut count = 0u64;
    for x in [0u64, 16, 15, 17, u64::MAX, 1] {
        let value = (x.rotate_left(17) ^ x.wrapping_mul(37)).wrapping_mul(3);
        count += 1;
        let result = x.wrapping_add(count);
        assert_eq!(
            conditional(&object, x),
            result.wrapping_add(if x < 16 { 0 } else { value })
        );
        count += 1;
        let result = x.wrapping_add(count);
        assert_eq!(
            always_adjust(&object, x),
            result.wrapping_add(if x < 16 { 7 } else { value })
        );
        count += 1;
        let result = x.wrapping_add(count);
        assert_eq!(
            conditional_product(&object, x),
            result.wrapping_mul(if x < 16 { value } else { 1 })
        );
        count += 1;
        assert_eq!(forward(&object, x), x.wrapping_add(count));
    }

    let relay_image = unsafe { Library::open(paths.next().unwrap()) }.unwrap();
    let relay = RelayModule::try_from(relay_image.module()).unwrap();
    let targets = [module.create(), module.create()];
    let apply = module.bind_apply_array(&targets).unwrap();
    // Two state pointers and a single method entry fit in three native words.
    assert_eq!(
        std::mem::size_of_val(&apply),
        3 * std::mem::size_of::<usize>()
    );
    let route = move |request: u64| apply((request & 1) as usize, request >> 1);
    U64Callbacks::scope(|callbacks| {
        let listener = relay.register(callbacks.borrow(&route));
        assert_eq!(listener.submit(100 << 1), 101);
        assert_eq!(listener.submit((100 << 1) | 1), 101);
        assert_eq!(listener.submit(100 << 1), 102);
    });
}
