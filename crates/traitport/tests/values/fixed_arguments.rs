//! Check the bytes delivered to an existing value entry and custom encoder fallback.
use traitport::__private::{CallBuffer, Export, Slice, ValueTable};
use traitport::{interface, AbiValue, Root};
use std::cell::Cell;

type Fee = i16;

#[interface(id = "test.request.bytes", version = 1)]
trait Packet {
    fn inspect(
        &self,
        fee: &Fee,
        flag: bool,
        index: isize,
        price: u128,
        unit: (),
        ratio: f32,
    ) -> Vec<u8>;
}

#[derive(Default)]
struct Reader;
impl Packet for Reader {
    fn inspect(&self, _: &Fee, _: bool, _: isize, _: u128, _: (), _: f32) -> Vec<u8> {
        unreachable!()
    }
}

#[test]
fn old_buffer_entry_receives_the_exact_unpadded_wire_bytes() {
    // Return the request verbatim inside a Vec reply, bypassing the generated decoder.
    unsafe extern "C" fn echo(_: *mut (), _: usize, bytes: Slice<'_, u8>) -> CallBuffer {
        let bytes = bytes.as_slice();
        let mut reply = (bytes.len() as u64).to_le_bytes().to_vec();
        reply.extend_from_slice(bytes);
        CallBuffer::new(reply)
    }
    static TABLE: ValueTable = ValueTable {
        call: echo,
        ..PacketModule::value_table::<Reader>()
    };
    static EXPORTS: &[Export] = &[unsafe {
        Export::new(
            "test.request.bytes@1|traitport-values-le-v1",
            (&TABLE as *const ValueTable).cast(),
        )
    }];
    let root = Root::new(EXPORTS);
    let object = PacketScalarModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let price = (1u128 << 127) + 37;
    let bits = 0xffc0_0029u32;
    let actual = object.inspect(&-123, true, -2, price, (), f32::from_bits(bits));
    let expected = [
        &(-123i16).to_le_bytes()[..],
        &[1],
        &(-2i64).to_le_bytes(),
        &price.to_le_bytes(),
        &bits.to_le_bytes(),
    ]
    .concat();
    assert_eq!(actual, expected);
}

thread_local! { static ENCODE_CALLS: Cell<usize> = const { Cell::new(0) }; }

// An existing codec with a scalar return writer may still require the full Vec
// when encoding input. Its request encoder must run exactly once.
struct EditPrefix(u8);
impl AbiValue for EditPrefix {
    const SCALAR_RETURN: Option<(usize, fn(&Self) -> u64)> = Some((1, |v| u64::from(v.0)));
    fn descriptor() -> String {
        u8::descriptor()
    }
    fn encode(&self, out: &mut Vec<u8>) {
        ENCODE_CALLS.with(|count| count.set(count.get() + 1));
        out[0] = 42;
        out.push(self.0);
    }
    fn decode(bytes: &mut &[u8]) -> Self {
        Self(u8::decode(bytes))
    }
}

struct Block([u8; 256]);
const STACK_SIZE: usize = 2;
impl AbiValue for Block {
    const FIXED_ARGUMENT: Option<(usize, fn(&Self, &mut [u8]))> =
        Some((256, |v, out| out.copy_from_slice(&v.0)));
    fn descriptor() -> String {
        <[u8; 256]>::descriptor()
    }
    fn encode(&self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&self.0);
    }
    fn decode(bytes: &mut &[u8]) -> Self {
        Self(<[u8; 256]>::decode(bytes))
    }
}
#[interface(id = "test.request.fallback", version = 1)]
trait Sum {
    fn edited(&self, prefix: u8, suffix: EditPrefix) -> u16;
    fn block(&self, block: Block, n: u8) -> u16;
    fn pair(&self, values: [u8; STACK_SIZE]) -> u8;
}
impl Sum for Reader {
    fn pair(&self, values: [u8; STACK_SIZE]) -> u8 {
        values[0] + values[1]
    }
    fn edited(&self, prefix: u8, suffix: EditPrefix) -> u16 {
        u16::from(prefix) + u16::from(suffix.0)
    }
    fn block(&self, block: Block, n: u8) -> u16 {
        u16::from(block.0[255]) + u16::from(n)
    }
}
#[test]
fn context_dependent_and_oversize_requests_keep_the_original_writers() {
    static EXPORTS: &[Export] = &[SumModule::export_scalar::<Reader>()];
    let root = Root::new(EXPORTS);
    let object = SumScalarModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    ENCODE_CALLS.with(|count| count.set(0));
    assert_eq!(object.edited(1, EditPrefix(5)), 47);
    assert_eq!(object.block(Block([200; 256]), 59), 259);
    assert_eq!(object.pair([3, 9]), 12);
    assert_eq!(ENCODE_CALLS.with(Cell::get), 1);
    assert_eq!(
        traitport::__private::request_stack_size(&[Some(256), Some(1)]),
        None
    );
    assert_eq!(
        traitport::__private::request_stack_size(&[Some(1), Some(usize::MAX)]),
        None
    );
}
