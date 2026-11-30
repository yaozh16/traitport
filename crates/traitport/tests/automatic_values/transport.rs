//! Verify actual argument and field addresses through ordinary trait dispatch.
use traitport::{
    data::{String, Vec},
    interface, AbiOwned, Root,
};

#[repr(C)]
#[derive(AbiOwned, Debug, PartialEq)]
struct Record {
    id: u64,
    title: String,
    tags: Vec<String>,
    values: Vec<u64>,
}

fn record() -> Record {
    Record {
        id: 41,
        title: "title\0世界".into(),
        tags: [String::from("first"), String::from("second")].into(),
        values: [0, u64::MAX, 17].into(),
    }
}

fn fields(value: &Record) -> [usize; 5] {
    [
        value.title.as_ptr() as usize,
        value.tags.as_ptr() as usize,
        value.tags[0].as_ptr() as usize,
        value.tags[1].as_ptr() as usize,
        value.values.as_ptr() as usize,
    ]
}

#[interface(id = "test.automatic.transport", version = 1)]
trait Transport {
    fn address(&self, value: &Record) -> usize;
    fn fields(&self, value: &Record) -> [usize; 5];
    fn exchange(&mut self, value: Record) -> Record;
    fn build(&mut self) -> Record;
    fn last_fields(&self) -> [usize; 5];
    fn calls(&self) -> u64;
    fn views(&self, text: &str, values: &[u64], tags: &[String]) -> [usize; 3];
    fn units(&self, values: &[()]) -> usize;
}

#[derive(Default)]
struct Store {
    calls: u64,
    last_fields: [usize; 5],
}
static MODERN: &[traitport::__private::Export] = &[TransportModule::export::<Store>()];
static LEGACY: &[traitport::__private::Export] = &[TransportModule::export_legacy::<Store>()];
traitport::export!(scalar_returns; TransportModule => Store);
impl Transport for Store {
    fn address(&self, value: &Record) -> usize {
        value as *const Record as usize
    }
    fn fields(&self, value: &Record) -> [usize; 5] {
        fields(value)
    }
    fn exchange(&mut self, mut value: Record) -> Record {
        self.calls += 1;
        self.last_fields = fields(&value);
        value.id += 1;
        value
    }
    fn build(&mut self) -> Record {
        self.calls += 1;
        let mut value = record();
        value.title.reserve(128);
        value.values.reserve(128);
        self.last_fields = fields(&value);
        value
    }
    fn last_fields(&self) -> [usize; 5] {
        self.last_fields
    }
    fn calls(&self) -> u64 {
        self.calls
    }
    fn views(&self, text: &str, values: &[u64], tags: &[String]) -> [usize; 3] {
        assert_eq!(text, "borrow\0世界");
        assert_eq!(values, [1, u64::MAX]);
        assert_eq!(tags[0], "tag");
        [
            text.as_ptr() as usize,
            values.as_ptr() as usize,
            tags.as_ptr() as usize,
        ]
    }
    fn units(&self, values: &[()]) -> usize {
        values.len()
    }
}

#[test]
#[cfg(any(unix, windows))]
fn ordinary_trait_calls_borrow_the_original_record_and_move_all_field_allocations() {
    let root = Root::new(MODERN);
    let mut object = TransportModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let service: &mut dyn Transport = &mut object;
    let mut input = record();
    // Address stability applies to allocations. Inline text moves with its owner.
    input.title.reserve(128);
    let original = fields(&input);
    assert_eq!(service.address(&input), &input as *const Record as usize);
    assert_eq!(service.fields(&input), original);

    let output = service.exchange(input);
    assert_eq!(output.id, 42);
    assert_eq!(service.last_fields(), original);
    assert_eq!(fields(&output), original);
    assert_eq!(output.title, "title\0世界");
    assert_eq!(output.values, [0, u64::MAX, 17]);

    let built = service.build();
    assert_eq!(fields(&built), service.last_fields());
    assert!(built.title.capacity() >= 128);
    assert!(built.values.capacity() >= 128);
    assert_eq!(built, record());
    assert_eq!(service.calls(), 2);
}

#[test]
#[cfg(any(unix, windows))]
fn native_fat_borrows_preserve_addresses_and_zero_sized_lengths() {
    let root = Root::new(MODERN);
    let object = TransportModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let service: &dyn Transport = &object;
    let text = std::string::String::from("borrow\0世界");
    let values = [1, u64::MAX];
    let tags = [String::from("tag")];
    assert_eq!(
        service.views(&text, &values, &tags),
        [
            text.as_ptr() as usize,
            values.as_ptr() as usize,
            tags.as_ptr() as usize,
        ]
    );
    assert_eq!(service.units(&[]), 0);
    assert_eq!(service.units(&[(); 7]), 7);
}

#[test]
fn ordinary_binding_reconstructs_borrowed_values_from_a_legacy_export() {
    let root = Root::new(LEGACY);
    let mut object = TransportModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let service: &mut dyn Transport = &mut object;
    let input = record();
    assert_ne!(service.address(&input), &input as *const Record as usize);
    // The source allocations remain live, so reconstructed nonempty fields cannot alias them.
    for (received, original) in service.fields(&input).into_iter().zip(fields(&input)) {
        assert_ne!(received, original);
    }
    let result = service.exchange(input);
    assert_eq!(result.id, 42);
    assert_eq!(result.title, "title\0世界");
    assert_eq!(result.tags, ["first", "second"]);
    assert_eq!(result.values, [0, u64::MAX, 17]);
    assert_eq!(service.calls(), 1);
}

#[test]
fn scalar_export_keeps_the_original_value_table_resolvable() {
    let root = traitport_root_v1();
    let module = unsafe { root.module() };
    assert!(module
        .resolve("test.automatic.transport@1|traitport-values-le-v1")
        .is_ok());
    assert!(module
        .resolve("test.automatic.transport@1|traitport-values-le-v1|scalar-returns@1")
        .is_ok());
    let mut object = TransportModule::bind(module).unwrap().create();
    assert_eq!(object.exchange(record()).id, 42);
    assert_eq!(object.calls(), 1);
}
