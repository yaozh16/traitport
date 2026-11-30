//! Caller buffers retain their address and expose writes across generated call paths.
#[traitport::interface(id = "test.writable", version = 1)]
trait Sequence {
    fn start(seed: &mut [u32]) -> Self;
    fn write(&mut self, output: &mut [u32]) -> usize;
}

#[traitport::interface(id = "test.writable", version = 1)]
trait ReadOnly {
    fn start(seed: &mut [u32]) -> Self;
    fn write(&mut self, output: &[u32]) -> usize;
}

struct Counter(u32);
impl Sequence for Counter {
    fn start(seed: &mut [u32]) -> Self {
        let n = seed[0];
        seed[0] = 0;
        Self(n)
    }
    fn write(&mut self, output: &mut [u32]) -> usize {
        for value in output.iter_mut() {
            *value = self.0;
            self.0 += 1;
        }
        output.as_ptr() as usize
    }
}

traitport::export!(buffered, packed, heap, transient; SequenceModule => Counter);

#[test]
fn writable_arguments_preserve_identity_order_and_exclusivity() {
    let root = traitport_root_v1();
    // All code and tables in this fixture are linked for the lifetime of the test.
    let module = unsafe { root.module() };
    assert!(ReadOnlyModule::bind(module).is_err());
    let mut seed = [7];
    let mut object = SequenceModule::bind(module).unwrap().start(&mut seed);
    assert_eq!(seed, [0]);
    let mut values = [99; 5];
    let mut write = object.bind_write();
    let address = values[1..].as_ptr() as usize;
    assert_eq!(write(&mut values[1..3]), address);
    write(&mut []);
    write(&mut values[3..4]);
    assert_eq!(values, [99, 7, 8, 9, 99]);

    let transient = SequenceTransient::try_from(module).unwrap();
    transient.write((&mut [11],), (&mut values[2..4],));
    assert_eq!(values, [99, 7, 11, 12, 99]);
}

#[test]
fn optional_storage_forms_write_into_the_callers_buffer() {
    let root = traitport_root_v1();
    // The provider and all optional tables are linked into this executable.
    let module = unsafe { root.module() };
    let mut values = [0; 3];
    let heap = SequenceHeapModule::try_from(module).unwrap();
    heap.start(&mut [3]).write(&mut values[..1]);
    let buffered = SequenceBufferedModule::<1>::try_from(module).unwrap();
    buffered.start(&mut [5]).bind_write()(&mut values[1..2]);
    let mut packed = SequencePackedModule::try_from(module)
        .unwrap()
        .collection(1);
    let index = packed.start(&mut [7]);
    packed.write(index, &mut values[2..]);
    assert_eq!(values, [3, 5, 7]);
}
