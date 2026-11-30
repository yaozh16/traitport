//! Select an actual collection width from mixed native layouts and check both placements.
use traitport::{with_buffer_capacity, Root};
use std::mem::{size_of, size_of_val};

#[traitport::interface(id = "test.capacity", version = 1)]
trait Gauge {
    fn create(value: u8) -> Self;
    fn read(&self) -> u8;
    fn address(&self) -> usize;
}
struct Bytes<const N: usize>([u8; N]);
impl<const N: usize> Gauge for Bytes<N> {
    fn create(value: u8) -> Self {
        Self([value; N])
    }
    fn read(&self) -> u8 {
        self.0.first().copied().unwrap_or(0)
    }
    fn address(&self) -> usize {
        self as *const _ as usize
    }
}
#[repr(align(128))]
struct Aligned(u8);
impl Gauge for Aligned {
    fn create(value: u8) -> Self {
        Self(value)
    }
    fn read(&self) -> u8 {
        self.0
    }
    fn address(&self) -> usize {
        self as *const _ as usize
    }
}

const WORD: usize = size_of::<usize>();
macro_rules! root {
    ($state:ty) => {{
        static EXPORTS: [traitport::__private::Export; 1] =
            [GaugeModule::export_buffered::<$state>()];
        Root::new(&EXPORTS)
    }};
}

#[test]
fn offered_width_preserves_each_origins_placement() {
    let roots = [
        root!(Bytes<1>),
        root!(Bytes<{ 2 * WORD + 1 }>),
        root!(Bytes<{ 9 * WORD }>),
        root!(Aligned),
    ];
    let layouts = roots
        .each_ref()
        .map(|root| GaugeBufferedLayout::try_from(unsafe { root.module() }).unwrap());
    assert_eq!(
        layouts.map(|layout| layout.inline_words()),
        [Some(0), Some(3), Some(9), None]
    );
    with_buffer_capacity!(layouts, [8, 1, 4, 2], |WORDS| {
        assert_eq!(WORDS, 4);
        let modules = layouts.map(|layout| layout.bind::<WORDS>());
        let mut rows = GaugeTaggedCollection::<WORDS>::with_capacity(0);
        for (i, module) in modules.iter().enumerate() {
            let object = module.create(i as u8 + 10);
            let begin = &object as *const _ as usize;
            let inline = (begin..begin + size_of_val(&object)).contains(&object.address());
            assert_eq!(inline, i < 2);
            assert!(rows.try_push(object).is_ok());
        }
        let read = GaugeTaggedDispatch::read(
            &rows,
            traitport::origins![modules[2], modules[0], modules[3], modules[1]],
        )
        .unwrap();
        assert_eq!([read(0), read(1), read(2), read(3)], [10, 11, 12, 13]);
    });
    // The ceiling excludes an oversized state. Offering another width makes it inline.
    let selected = with_buffer_capacity!(layouts, [2, 10], |N| N);
    assert_eq!(selected, 10);
    assert_eq!(with_buffer_capacity!(&layouts[2..], [4, 2, 8], |N| N), 2);
    assert_eq!(with_buffer_capacity!(&layouts[..0], [4, 0, 8], |N| N), 0);
    const LIMIT: usize = 8;
    assert_eq!(with_buffer_capacity!(layouts, [LIMIT, 2], |LIMIT| LIMIT), 8);
}

#[test]
fn zero_capacity_retains_the_physical_pointer_slot() {
    let roots = [
        root!(Bytes<0>),
        root!(Bytes<WORD>),
        root!(Bytes<{ WORD + 1 }>),
    ];
    let layouts = roots
        .each_ref()
        .map(|root| GaugeBufferedLayout::try_from(unsafe { root.module() }).unwrap());
    with_buffer_capacity!(layouts, [0], |WORDS| {
        for (i, layout) in layouts.iter().enumerate() {
            let object = layout.bind::<WORDS>().create(7);
            let begin = &object as *const _ as usize;
            assert_eq!(
                (begin..begin + size_of_val(&object)).contains(&object.address()),
                i < 2
            );
            assert_eq!(object.read(), if i == 0 { 0 } else { 7 });
        }
    });
}
