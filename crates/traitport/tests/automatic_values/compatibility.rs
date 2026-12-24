//! Different native layouts and standard containers retain the common value contract.
use traitport::{interface, AbiOwned, AbiValue, Root};

mod compact {
    use super::*;
    #[repr(C)]
    #[derive(AbiOwned)]
    pub struct Record {
        pub id: u64,
        pub text: traitport::data::String,
    }
    #[interface(id = "test.automatic.layout", version = 1)]
    pub trait Records {
        fn address(&self, value: &Record) -> usize;
        fn exchange(&mut self, value: Record) -> Record;
    }
    #[derive(Default)]
    pub struct Store;
    impl Records for Store {
        fn address(&self, value: &Record) -> usize {
            value as *const Record as usize
        }
        fn exchange(&mut self, mut value: Record) -> Record {
            value.id += 1;
            value
        }
    }
}

mod aligned {
    use super::*;
    #[repr(C, align(64))]
    #[derive(AbiOwned)]
    pub struct Record {
        pub id: u64,
        pub text: traitport::data::String,
    }
    #[interface(id = "test.automatic.layout", version = 1)]
    pub trait Records {
        fn address(&self, value: &Record) -> usize;
        fn exchange(&mut self, value: Record) -> Record;
    }
    #[derive(Default)]
    pub struct Store;
    impl Records for Store {
        fn address(&self, value: &Record) -> usize {
            value as *const Record as usize
        }
        fn exchange(&mut self, mut value: Record) -> Record {
            value.id += 1;
            value
        }
    }
}

#[test]
fn matching_wire_records_with_different_native_layouts_use_value_transmission() {
    use aligned::Records as _;
    use compact::Records as _;
    assert_eq!(compact::Record::descriptor(), aligned::Record::descriptor());
    assert_ne!(
        std::mem::align_of::<compact::Record>(),
        std::mem::align_of::<aligned::Record>()
    );
    if let (Some(left), Some(right)) = (compact::Record::NATIVE, aligned::Record::NATIVE) {
        assert_ne!(left.descriptor(), right.descriptor());
    }
    static COMPACT: &[traitport::__private::Export] =
        &[compact::RecordsModule::export::<compact::Store>()];
    static ALIGNED: &[traitport::__private::Export] =
        &[aligned::RecordsModule::export::<aligned::Store>()];
    let root = Root::new(ALIGNED);
    let mut object = compact::RecordsModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let input = compact::Record {
        id: 7,
        text: "compact".into(),
    };
    assert_ne!(
        object.address(&input),
        &input as *const compact::Record as usize
    );
    let output = object.exchange(input);
    assert_eq!(output.id, 8);
    assert_eq!(output.text, "compact");

    let root = Root::new(COMPACT);
    let mut object = aligned::RecordsModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let input = aligned::Record {
        id: 13,
        text: "aligned".into(),
    };
    assert_ne!(
        object.address(&input),
        &input as *const aligned::Record as usize
    );
    let output = object.exchange(input);
    assert_eq!(output.id, 14);
    assert_eq!(output.text, "aligned");
}

mod stable {
    use super::*;
    use traitport::data::{String, Vec};
    #[repr(C)]
    #[derive(AbiOwned, Debug, PartialEq)]
    pub struct Record {
        pub title: String,
        pub tags: Vec<String>,
        pub values: Vec<u64>,
    }
    #[interface(id = "test.automatic.containers", version = 1)]
    pub trait Records {
        fn title_address(&self, value: &Record) -> usize;
        fn exchange(&self, value: Record) -> Record;
    }
    #[derive(Default)]
    pub struct Store;
    impl Records for Store {
        fn title_address(&self, value: &Record) -> usize {
            value.title.as_ptr() as usize
        }
        fn exchange(&self, value: Record) -> Record {
            value
        }
    }
}

mod standard {
    use super::*;
    // AbiOwned is safe here, but standard containers cannot authorize native ownership.
    #[repr(C)]
    #[derive(AbiOwned, Debug, PartialEq)]
    pub struct Record {
        pub title: String,
        pub tags: Vec<String>,
        pub values: Vec<u64>,
    }
    #[interface(id = "test.automatic.containers", version = 1)]
    pub trait Records {
        fn title_address(&self, value: &Record) -> usize;
        fn exchange(&self, value: Record) -> Record;
    }
    #[derive(Default)]
    pub struct Store;
    impl Records for Store {
        fn title_address(&self, value: &Record) -> usize {
            value.title.as_ptr() as usize
        }
        fn exchange(&self, value: Record) -> Record {
            value
        }
    }
}

#[test]
fn stable_and_standard_containers_interoperate_in_both_directions_and_with_legacy_exports() {
    use stable::Records as _;
    use standard::Records as _;
    assert_eq!(stable::Record::descriptor(), standard::Record::descriptor());
    assert!(standard::Record::NATIVE.is_none());
    static STANDARD: &[traitport::__private::Export] =
        &[standard::RecordsModule::export::<standard::Store>()];
    static STANDARD_LEGACY: &[traitport::__private::Export] =
        &[standard::RecordsModule::export_legacy::<standard::Store>()];
    static STABLE: &[traitport::__private::Export] =
        &[stable::RecordsModule::export::<stable::Store>()];
    static STABLE_LEGACY: &[traitport::__private::Export] =
        &[stable::RecordsModule::export_legacy::<stable::Store>()];
    for exports in [STANDARD, STANDARD_LEGACY] {
        let root = Root::new(exports);
        let object = stable::RecordsModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        let input = stable::Record {
            title: "wire\0世界".into(),
            tags: [
                traitport::data::String::from("one"),
                traitport::data::String::from("two"),
            ]
            .into(),
            values: [1, u64::MAX].into(),
        };
        assert_ne!(object.title_address(&input), input.title.as_ptr() as usize);
        let output = object.exchange(input);
        assert_eq!(output.title, "wire\0世界");
        assert_eq!(output.tags, ["one", "two"]);
        assert_eq!(output.values, [1, u64::MAX]);
    }
    for exports in [STABLE, STABLE_LEGACY] {
        let root = Root::new(exports);
        let object = standard::RecordsModule::bind(unsafe { root.module() })
            .unwrap()
            .create();
        let input = standard::Record {
            title: "other\0世界".into(),
            tags: vec!["left".into(), "right".into()],
            values: vec![0, 9],
        };
        assert_ne!(object.title_address(&input), input.title.as_ptr() as usize);
        let output = object.exchange(input);
        assert_eq!(output.title, "other\0世界");
        assert_eq!(output.tags, ["left", "right"]);
        assert_eq!(output.values, [0, 9]);
    }
}

mod borrowed_keys {
    use super::*;
    // Aliases must negotiate by element type, independently of the argument spelling.
    pub type Key<'a> = traitport::data::Utf8View<'a>;

    #[interface(id = "test.automatic.keys", version = 1)]
    pub trait Keys {
        fn read(&self, prefix: &str, keys: &[Key<'_>], tail: u64) -> String;
    }

    #[derive(Default)]
    pub struct Store;
    impl Keys for Store {
        fn read(&self, prefix: &str, keys: &[Key<'_>], tail: u64) -> String {
            let mut text = String::from(prefix);
            for key in keys {
                text.push('|');
                text.push_str(key.as_str());
            }
            format!("{text}:{tail}")
        }
    }
}

mod owned_keys {
    use super::*;
    use traitport::data::String as Key;

    #[interface(id = "test.automatic.keys", version = 1)]
    pub trait Keys {
        fn read(&self, prefix: &str, keys: &[Key], tail: u64) -> String;
    }

    #[derive(Default)]
    pub struct Store;
    impl Keys for Store {
        fn read(&self, prefix: &str, keys: &[Key], tail: u64) -> String {
            let mut text = String::from(prefix);
            for key in keys {
                text.push('|');
                text.push_str(key.as_str());
            }
            format!("{text}:{tail}")
        }
    }
}

#[test]
fn text_slices_exchange_empty_and_multibyte_keys_with_owned_and_legacy_peers() {
    use borrowed_keys::Keys as _;
    use owned_keys::Keys as _;
    use traitport::data::{String as Owned, Utf8View};

    static VIEWS: &[traitport::__private::Export] =
        &[borrowed_keys::KeysModule::export::<borrowed_keys::Store>()];
    static LEGACY_VIEWS: &[traitport::__private::Export] =
        &[borrowed_keys::KeysModule::export_legacy::<
            borrowed_keys::Store,
        >()];
    static OWNED: &[traitport::__private::Export] =
        &[owned_keys::KeysModule::export::<owned_keys::Store>()];
    static LEGACY_OWNED: &[traitport::__private::Export] =
        &[owned_keys::KeysModule::export_legacy::<owned_keys::Store>()];

    let keys = ["", "雪\0", "longer than inline capacity"];
    let views = keys.map(Utf8View::new);
    let owners = keys.map(Owned::from);
    for exports in [VIEWS, LEGACY_VIEWS, OWNED, LEGACY_OWNED] {
        let root = Root::new(exports);
        let module = unsafe { root.module() };
        let view_client = borrowed_keys::KeysModule::bind(module).unwrap().create();
        let owner_client = owned_keys::KeysModule::bind(module).unwrap().create();
        let expected = "a||雪\0|longer than inline capacity:17";
        assert_eq!(view_client.read("a", &views, 17), expected);
        assert_eq!(owner_client.read("a", &owners, 17), expected);
        assert_eq!(view_client.read("b", &[], 2), "b:2");
        assert_eq!(owner_client.read("b", &[], 2), "b:2");
    }
}
