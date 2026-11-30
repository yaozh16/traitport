//! Compare numeric sequence encodings to the individual wire values and exercise custom codecs.
use traitport::{interface, AbiValue, Root};
use std::cell::Cell;

fn check<T: AbiValue + Copy, const N: usize>(values: [T; N]) {
    let mut want = vec![0x7f];
    for v in &values {
        v.encode(&mut want);
    }
    let mut array = vec![0x7f];
    values.encode(&mut array);
    assert_eq!(array, want);
    let mut raw = vec![0x7f];
    T::encode_slice(&values, &mut raw);
    assert_eq!(raw, want);
    let mut framed = vec![0x7f];
    values.to_vec().encode(&mut framed);
    assert_eq!(
        &framed[..1 + 8],
        [&[0x7f], &(N as u64).to_le_bytes()[..]].concat()
    );
    assert_eq!(&framed[9..], &want[1..]);
    // Bulk decoding must preserve floating-point bits and the following field.
    framed.push(0xc1);
    let mut input = &framed[1..];
    let decoded = Vec::<T>::decode(&mut input);
    assert_eq!(input, [0xc1]);
    let mut encoded = Vec::new();
    decoded.encode(&mut encoded);
    assert_eq!(encoded, framed[1..framed.len() - 1]);
}
#[test]
fn sequences_match_signed_unsigned_and_float_wire_bits() {
    check([0u8, 255, 19]);
    check([i8::MIN, -1, 1]);
    check([0x0123u16, 0xff09]);
    check([i16::MIN, i16::MAX]);
    check([u32::MAX, 0x9876_54]);
    check([i32::MIN, -942]);
    check([1u64 << 43, 17]);
    check([i64::MIN, -27]);
    check([1u128 << 117, u128::MAX]);
    check([i128::MIN, -1]);
    check([0usize, usize::MAX]);
    check([isize::MIN, 9]);
    check([f32::from_bits(0x7fc00501), -0.0, f32::INFINITY]);
    check([f64::from_bits(0xfff8000012300543), -0.0, f64::NEG_INFINITY]);
    check::<u32, 0>([]);
    check([false, true]);
    check([(); 13]);
    let mut wire = Vec::new();
    vec![vec![0x0102u16], vec![]].encode(&mut wire);
    assert_eq!(
        wire,
        [
            &2u64.to_le_bytes()[..],
            &1u64.to_le_bytes(),
            &[2, 1],
            &0u64.to_le_bytes()
        ]
        .concat()
    );
}
thread_local! {static WRITES:Cell<usize>=const{Cell::new(0)};}
struct Stamp;
impl AbiValue for Stamp {
    fn descriptor() -> String {
        "stamp".into()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        WRITES.set(WRITES.get() + 1);
        out.push(out.len() as u8);
    }
    fn decode(input: &mut &[u8]) -> Self {
        let _ = u8::decode(input);
        Self
    }
}
#[interface(id = "exp.test.sequence-args", version = 1)]
trait Inspect {
    fn words(&self, tag: u8, words: &[u16], stamps: &[Stamp]) -> u64;
}
#[derive(Default)]
struct Reader;
impl Inspect for Reader {
    fn words(&self, tag: u8, words: &[u16], stamps: &[Stamp]) -> u64 {
        words
            .iter()
            .fold(u64::from(tag), |n, w| n.rotate_left(3) ^ u64::from(*w))
            + stamps.len() as u64
    }
}
#[test]
fn ordinary_slice_calls_preserve_the_frame_and_custom_writers() {
    use traitport::__private::{CallBuffer, Export, Slice, ValueTable};
    unsafe extern "C" fn receive(_: *mut (), _: usize, bytes: Slice<'_, u8>) -> CallBuffer {
        let mut wire = bytes.as_slice();
        assert_eq!(u8::decode(&mut wire), 3);
        assert_eq!(u64::decode(&mut wire), 2);
        assert_eq!(&wire[..4], [0x11, 0xaa, 0xff, 0x22]);
        wire = &wire[4..];
        assert_eq!(u64::decode(&mut wire), 3);
        assert_eq!(wire, [21, 22, 23]);
        CallBuffer::new(37u64.to_le_bytes().into())
    }
    static TABLE: ValueTable = ValueTable {
        call: receive,
        ..InspectModule::value_table::<Reader>()
    };
    static EXPORTS: &[Export] = &[unsafe {
        Export::new(
            "exp.test.sequence-args@1|traitport-values-le-v1",
            (&TABLE as *const ValueTable).cast(),
        )
    }];
    let root = Root::new(EXPORTS);
    let obj = InspectModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    WRITES.set(0);
    assert_eq!(obj.words(3, &[0xaa11, 0x22ff], &[Stamp, Stamp, Stamp]), 37);
    assert_eq!(WRITES.get(), 3);
}
