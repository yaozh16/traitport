//! Exercise nested construction, destruction and alignment in a shared state arena.
use traitport::{
    interface, Root, StateArena, StateRegion, U64PairCallback, U64PairCallbacks, U64PairHandler,
};
use std::cell::{Cell, RefCell};

#[interface(id = "tests.arena.leaf", version = 1)]
trait Item<'a> {
    fn make(region: StateRegion<'a>, id: u64) -> Self;
    fn address(&self) -> usize;
    fn read(&self) -> u64;
    fn add(&mut self, v: u64);
}

thread_local! {
    static RELEASES: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static EMPTY_DROPS: Cell<usize> = const { Cell::new(0) };
}

#[repr(align(256))]
struct Value<const N: usize> {
    id: u64,
    payload: [u64; N],
}
impl<const N: usize> Item<'_> for Value<N> {
    fn make(_: StateRegion<'_>, id: u64) -> Self {
        Self {
            id,
            payload: [id; N],
        }
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
    fn read(&self) -> u64 {
        self.payload[N - 1]
    }
    fn add(&mut self, v: u64) {
        self.payload[N - 1] += v;
    }
}
impl<const N: usize> Drop for Value<N> {
    fn drop(&mut self) {
        RELEASES.with_borrow_mut(|log| log.push(self.id));
    }
}
struct Values<const N: usize>;
impl<const N: usize> ItemProvider for Values<N> {
    type Object<'a> = Value<N>;
}
#[repr(align(512))]
struct Empty;
impl Item<'_> for Empty {
    fn make(_: StateRegion<'_>, _: u64) -> Self {
        Self
    }
    fn address(&self) -> usize {
        std::ptr::from_ref(self).addr()
    }
    fn read(&self) -> u64 {
        0
    }
    fn add(&mut self, _: u64) {}
}
impl Drop for Empty {
    fn drop(&mut self) {
        EMPTY_DROPS.set(EMPTY_DROPS.get() + 1);
    }
}
struct Empties;
impl ItemProvider for Empties {
    type Object<'a> = Empty;
}

fn small() -> ItemModule<'static> {
    const ROOT: &Root = &Root::new(const { &[ItemModule::export::<Values<2>>()] });
    // This static directory and all of its method tables live in the test binary.
    ItemModule::try_from(unsafe { ROOT.module() }).unwrap()
}

#[interface(id = "tests.arena.parent", version = 1)]
trait Parent<'a> {
    fn open(id: u64, callback: U64PairCallback<'a>, region: traitport::StateRegion<'a>) -> Self;
    fn total(&self) -> u64;
    fn add(&mut self, v: u64);
}
struct ParentState<'a> {
    child: ItemObject<'a>,
    region: StateRegion<'a>,
    callback: U64PairCallback<'a>,
}
impl<'a> Parent<'a> for ParentState<'a> {
    fn open(id: u64, callback: U64PairCallback<'a>, region: StateRegion<'a>) -> Self {
        Self {
            child: small().make(region, id),
            region,
            callback,
        }
    }
    fn total(&self) -> u64 {
        self.callback.call(self.child.read())
    }
    fn add(&mut self, v: u64) {
        self.child.add(v)
    }
}
impl Drop for ParentState<'_> {
    fn drop(&mut self) {
        // Re-enter a factory during destruction. Its state and callback are still live.
        let last = small().make(self.region, self.total());
        drop(last);
    }
}
struct Parents;
impl ParentProvider for Parents {
    type Object<'a> = ParentState<'a>;
}
struct Rate;
impl U64PairHandler for Rate {
    fn call(a: u64, b: u64, x: u64) -> u64 {
        a * x + b
    }
}

#[test]
fn nested_factories_can_reenter_during_destruction() {
    traitport::StateRegions::scope(|regions| {
        let root = Root::new(const { &[ParentModule::export::<Parents>()] });
        let module = ParentModule::try_from(unsafe { root.module() }).unwrap();
        let arena = StateArena::new();
        U64PairCallbacks::scope::<Rate, _>(|source| {
            let mut first = module.open(11, source.bind(3, 7), regions.bind(&arena));
            let second = module.open(19, source.bind(1, 1), regions.bind(&arena));
            first.add(4);
            assert_eq!((first.total(), second.bind_total()()), (52, 20));
            drop(first);
            assert_eq!(second.total(), 20);
            drop(second);
        });
        RELEASES.with_borrow_mut(|v| assert_eq!(std::mem::take(v), [52, 11, 20, 19]));
    });
}

#[test]
fn independent_arenas_preserve_alignment_and_live_states_across_block_growth() {
    traitport::StateRegions::scope(|regions| {
        let large = Root::new(const { &[ItemModule::export::<Values<9000>>()] });
        let empty = Root::new(const { &[ItemModule::export::<Empties>()] });
        let large = ItemModule::try_from(unsafe { large.module() }).unwrap();
        let empty = ItemModule::try_from(unsafe { empty.module() }).unwrap();
        let arena = StateArena::new();
        let mut item = large.make(regions.bind(&arena), 91);
        let address = item.address();
        assert_eq!(address % 256, 0);
        let source = regions.bind(&arena);
        let others: Vec<_> = (0..600).map(|n| small().make(source, n)).collect();
        {
            let second = StateArena::new();
            let empties: Vec<_> = (0..8)
                .map(|n| empty.make(regions.bind(&second), n))
                .collect();
            assert!(empties.iter().all(|v| v.address() % 512 == 0));
        }
        assert_eq!(EMPTY_DROPS.get(), 8);
        assert_eq!(item.address(), address);
        item.bind_add()(7);
        assert_eq!(item.read(), 98);
        assert_eq!(others[245].read(), 245);
        drop(others);
        drop(item);
        RELEASES.with_borrow_mut(|v| {
            let drops = std::mem::take(v);
            assert_eq!(&drops[..600], (0..600).collect::<Vec<_>>());
            assert_eq!(drops[600..], [91]);
        });
    });
}
