//! Exhaust the byte dispatch registry without losing the rejected object or its origin.
use std::sync::atomic::{AtomicUsize, Ordering};
#[traitport::interface(id = "test.tagged-boundary", version = 1)]
trait Number {
    fn create(seed: u64) -> Self;
    fn value(&self) -> u64;
}
struct Value<const ID: usize>(u64);
static DROPS: AtomicUsize = AtomicUsize::new(0);
impl<const ID: usize> Number for Value<ID> {
    fn create(seed: u64) -> Self {
        Self(seed)
    }
    fn value(&self) -> u64 {
        self.0 + ID as u64
    }
}
impl<const ID: usize> Drop for Value<ID> {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}
macro_rules! exports {
 ($($n:literal),*) => { [$(NumberModule::export_buffered::<Value<$n>>()),*] };
}
static EXPORTS: [traitport::__private::Export; 257] = exports!(
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73,
    74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97,
    98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116,
    117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135,
    136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154,
    155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173,
    174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192,
    193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211,
    212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230,
    231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249,
    250, 251, 252, 253, 254, 255, 256
);
fn exercise<Index: traitport::DispatchIndex>(roots: &[traitport::Root]) {
    let mut values = NumberTaggedCollection::<1, Index>::with_capacity(0);
    let modules: Vec<_> = roots
        .iter()
        .map(|root| NumberBufferedModule::<1>::try_from(unsafe { root.module() }).unwrap())
        .collect();
    for (i, module) in modules.iter().enumerate() {
        assert_eq!(
            values
                .try_push(module.create(1000))
                .unwrap_or_else(|_| panic!("registry full")),
            i
        );
    }
    let reversed: Vec<_> = modules.into_iter().rev().collect();
    let bound = NumberTaggedDispatch::value(&values, reversed).unwrap();
    for i in 0..roots.len() {
        assert_eq!(
            (values.value(i), bound(i)),
            (1000 + i as u64, 1000 + i as u64)
        );
    }
}
#[test]
fn full_registry_returns_owner_and_existing_origins_still_fit() {
    let roots: Vec<_> = EXPORTS
        .iter()
        .map(|entry| traitport::Root::new(std::slice::from_ref(entry)))
        .collect();
    let mut values = NumberTaggedCollection::<1>::with_capacity(0);
    for root in &roots[..256] {
        let module = NumberBufferedModule::<1>::try_from(unsafe { root.module() }).unwrap();
        assert!(values.try_push(module.create(1000)).is_ok());
    }
    for i in 0..256 {
        assert_eq!(values.value(i), 1000 + i as u64);
    }
    assert_eq!(DROPS.load(Ordering::Relaxed), 0);
    let last = NumberBufferedModule::<1>::try_from(unsafe { roots[256].module() }).unwrap();
    // Every used origin is present, but the last used ordinal would need nine bits.
    let shifted: Vec<_> = std::iter::once(last)
        .chain(
            roots[..256]
                .iter()
                .map(|root| NumberBufferedModule::<1>::try_from(unsafe { root.module() }).unwrap()),
        )
        .collect();
    assert!(NumberTaggedDispatch::value(&values, shifted.as_slice()).is_none());
    let returned = match values.try_push(last.create(1000)) {
        Err(value) => value,
        Ok(_) => panic!("unexpected insertion"),
    };
    assert_eq!(returned.value(), 1256);
    assert_eq!(values.len(), 256);
    let first = NumberBufferedModule::<1>::try_from(unsafe { roots[0].module() }).unwrap();
    assert_eq!(
        values
            .try_push(first.create(9999))
            .unwrap_or_else(|_| panic!("existing origin rejected")),
        256
    );
    assert_eq!(values.value(256), 9999);
    drop(returned);
    drop(values);
    assert_eq!(DROPS.load(Ordering::Relaxed), 258);
    exercise::<u16>(&roots);
    exercise::<usize>(&roots);
    assert_eq!(DROPS.load(Ordering::Relaxed), 772);
}

#[test]
fn failed_state_transfer_cannot_publish_a_tag_or_require_an_extra_origin() {
    use traitport::__private::TaggedRows;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    fn exercise<I: traitport::DispatchIndex>() {
        static TABLES: [u16; 3] = [11, 17, 23];
        let mut rows = TaggedRows::<usize, u16, I>::with_capacity(0);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let get = rows
                .bind(traitport::origins![], |m: &&u16| *m, |v| *v)
                .unwrap();
            get(0);
        }))
        .is_err());
        for (row, origin) in [1, 0, 1].into_iter().enumerate() {
            assert_eq!(rows.try_push(&TABLES[origin], row, |n| n), Ok(row));
        }
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let _ = rows.try_push(&TABLES[2], (), |_| panic!("state transfer failed"));
        }))
        .is_err());
        assert_eq!(rows.len(), 3);
        let get = rows
            .bind(traitport::origins![&TABLES[0], &TABLES[1]], |m| *m, |v| *v)
            .unwrap();
        assert_eq!([get(0), get(1), get(2)], [(&0, 17), (&1, 11), (&2, 17)]);
        assert!(catch_unwind(AssertUnwindSafe(|| get(usize::MAX))).is_err());
    }
    exercise::<u8>();
    exercise::<u16>();
    exercise::<usize>();
}

#[test]
fn bound_roles_cover_every_three_row_registration_and_roster_order() {
    use traitport::__private::TaggedRows;
    static TABLES: [u16; 3] = [10, 20, 30];
    fn check(
        rows: &TaggedRows<'static, usize, u16, u8>,
        modules: impl traitport::Origins<&'static u16>,
        order: &[usize; 3],
        represented: bool,
    ) {
        let get = rows.bind(modules, |m| *m, |v| *v);
        assert_eq!(get.is_some(), represented);
        if let Some(get) = get {
            for (i, &origin) in order.iter().enumerate() {
                assert_eq!(get(i), (&i, TABLES[origin]));
            }
        }
    }
    // Include repeated and missing origins as well as every permutation.
    let orders: Vec<_> = (0..3)
        .flat_map(|a| (0..3).flat_map(move |b| (0..3).map(move |c| [a, b, c])))
        .collect();
    for order in &orders {
        let mut rows = TaggedRows::<usize, u16, u8>::with_capacity(0);
        for (i, &origin) in order.iter().enumerate() {
            assert_eq!(rows.try_push(&TABLES[origin], i, |n| n), Ok(i));
        }
        for roster in &orders {
            let modules = roster.map(|i| &TABLES[i]);
            let [a, b, c] = modules;
            let represented = order.iter().all(|i| roster.contains(i));
            check(&rows, traitport::origins![a, b, c], order, represented);
            check(&rows, modules, order, represented);
            check(&rows, modules.to_vec(), order, represented);
            check(&rows, modules.as_slice(), order, represented);
        }
    }
}
