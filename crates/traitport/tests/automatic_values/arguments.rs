//! Verify original borrows and allocation ownership in a mixed native call.
use traitport::{
    data::{String, Vec},
    interface, AbiOwned, Root,
};

#[repr(C)]
#[derive(AbiOwned)]
struct Values {
    numbers: Vec<u64>,
    texts: Vec<String>,
}

#[repr(C)]
#[derive(AbiOwned)]
struct Result {
    borrowed_addresses: [usize; 3],
    values: Values,
}

#[interface(id = "test.automatic.mixed-arguments", version = 1)]
trait Transfer {
    fn combine(
        &self,
        text: &str,
        numbers: Vec<u64>,
        borrowed: &Values,
        texts: Vec<String>,
        array: &[u8; 4],
    ) -> Result;
}

#[derive(Default)]
struct Store;

impl Transfer for Store {
    fn combine(
        &self,
        text: &str,
        mut numbers: Vec<u64>,
        borrowed: &Values,
        texts: Vec<String>,
        array: &[u8; 4],
    ) -> Result {
        // Mutate the moved allocation using every borrowed input, then return its ownership.
        numbers[0] += text.len() as u64 + borrowed.numbers[0] + array[0] as u64;
        Result {
            borrowed_addresses: [
                text.as_ptr() as usize,
                borrowed as *const Values as usize,
                array.as_ptr() as usize,
            ],
            values: Values { numbers, texts },
        }
    }
}

#[test]
#[cfg(any(unix, windows))]
fn mixed_arguments_preserve_borrows_and_move_each_allocation_once() {
    static EXPORTS: &[traitport::__private::Export] = &[TransferModule::export::<Store>()];
    let root = Root::new(EXPORTS);
    let object = TransferModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let text = std::string::String::from("borrow\0世界");
    let borrowed = Values {
        numbers: [7, 11].into(),
        texts: [String::from("retained")].into(),
    };
    let numbers: Vec<u64> = [13, 17].into();
    let texts: Vec<String> = [String::from("moved")].into();
    let original = [
        numbers.as_ptr() as usize,
        texts.as_ptr() as usize,
        texts[0].as_ptr() as usize,
    ];
    let array = [19, 23, 29, 31];

    let result = object.combine(&text, numbers, &borrowed, texts, &array);
    assert_eq!(
        result.borrowed_addresses,
        [
            text.as_ptr() as usize,
            &borrowed as *const Values as usize,
            array.as_ptr() as usize,
        ]
    );
    assert_eq!(
        [
            result.values.numbers.as_ptr() as usize,
            result.values.texts.as_ptr() as usize,
            result.values.texts[0].as_ptr() as usize,
        ],
        original
    );
    assert_eq!(result.values.numbers, [13 + text.len() as u64 + 7 + 19, 17]);
    assert_eq!(result.values.texts, ["moved"]);
    assert_eq!(borrowed.numbers, [7, 11]);
    assert_eq!(borrowed.texts, ["retained"]);
    assert_eq!(text, "borrow\0世界");
    assert_eq!(array, [19, 23, 29, 31]);
}

#[interface(id = "test.automatic.text-addresses", version = 1)]
trait TextAddresses {
    fn addresses(&self, texts: &[traitport::data::Utf8View<'_>]) -> [usize; 2];
}

impl TextAddresses for Store {
    fn addresses(&self, texts: &[traitport::data::Utf8View<'_>]) -> [usize; 2] {
        [
            texts.as_ptr() as usize,
            texts[1].as_bytes().as_ptr() as usize,
        ]
    }
}

#[test]
fn native_text_slices_lend_the_descriptor_array_and_backing_bytes() {
    static EXPORTS: &[traitport::__private::Export] = &[TextAddressesModule::export::<Store>()];
    let root = Root::new(EXPORTS);
    let object = TextAddressesModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let text = std::string::String::from("雪\0a borrowed key");
    let views = ["", text.as_str()].map(traitport::data::Utf8View::new);
    assert_eq!(
        object.addresses(&views),
        [views.as_ptr() as usize, text.as_ptr() as usize]
    );
}
