//! Exercise borrowed text, mixed arguments, and old codecs that inspect surrounding bytes.
use traitport::{interface, AbiValue, Root};

#[derive(AbiValue)]
struct Tags {
    values: Vec<String>,
}

#[interface(id = "test.label-text", version = 1)]
trait Labels {
    fn address(&self, key: &str) -> usize;
    fn join(&mut self, left: &str, tags: Tags, right: &str) -> String;
    fn count(&self) -> usize;
}
#[derive(Default)]
struct Labeler(usize);
impl Labels for Labeler {
    fn address(&self, key: &str) -> usize {
        key.as_ptr() as usize
    }
    fn join(&mut self, left: &str, tags: Tags, right: &str) -> String {
        self.0 += 1;
        format!("{left}{}{right}", tags.values.join(","))
    }
    fn count(&self) -> usize {
        self.0
    }
}

#[test]
fn text_borrows_reach_the_provider_and_mixed_methods_share_state() {
    static EXPORTS: &[traitport::__private::Export] = &[LabelsModule::export_text::<Labeler>()];
    let root = Root::new(EXPORTS);
    let mut labels = LabelsTextModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let key = String::from("深\0夜");
    for text in [key.as_str(), &key[3..], &key[..0]] {
        assert_eq!(labels.address(text), text.as_ptr() as usize);
    }
    assert_eq!(
        labels.join(
            &key,
            Tags {
                values: vec!["1".into(), "2".into()]
            },
            "ß"
        ),
        "深\0夜1,2ß"
    );
    assert_eq!(labels.count(), 1);
}

// Advertise the same scalar encoding, while depending on the original full request.
struct Framed(u64);
impl AbiValue for Framed {
    fn descriptor() -> String {
        u64::descriptor()
    }
    fn encode(&self, output: &mut Vec<u8>) {
        assert_eq!(output.len(), 9);
        self.0.encode(output);
    }
    fn decode(input: &mut &[u8]) -> Self {
        assert_eq!(input.len(), 17);
        Self(u64::decode(input))
    }
}
#[interface(id = "test.text-codecs", version = 1)]
trait FramedLookup {
    fn lookup(&self, left: &str, n: Framed, right: &str) -> u64;
}
#[interface(id = "test.text-codecs", version = 1)]
trait PlainLookup {
    fn lookup(&self, left: &str, n: u64, right: &str) -> u64;
}
impl FramedLookup for Labeler {
    fn lookup(&self, left: &str, n: Framed, right: &str) -> u64 {
        n.0 + left.len() as u64 + right.len() as u64
    }
}
impl PlainLookup for Labeler {
    fn lookup(&self, left: &str, n: u64, right: &str) -> u64 {
        n + left.len() as u64 + right.len() as u64
    }
}

#[test]
fn a_context_dependent_codec_keeps_the_whole_request_on_either_side() {
    static FRAMED: &[traitport::__private::Export] = &[FramedLookupModule::export_text::<Labeler>()];
    static PLAIN: &[traitport::__private::Export] = &[PlainLookupModule::export_text::<Labeler>()];
    for exports in [FRAMED, PLAIN] {
        let root = Root::new(exports);
        let module = unsafe { root.module() };
        let object = FramedLookupTextModule::bind(module).unwrap().create();
        assert_eq!(object.lookup("x", Framed(42), "y"), 44);
        let object = PlainLookupTextModule::bind(module).unwrap().create();
        assert_eq!(object.lookup("x", 42, "y"), 44);
    }
}

#[test]
fn method_entries_keep_the_original_codec_when_text_layouts_differ() {
    static FRAMED: &[traitport::__private::Export] =
        &[FramedLookupModule::export_text_methods::<Labeler>()];
    static PLAIN: &[traitport::__private::Export] =
        &[PlainLookupModule::export_text_methods::<Labeler>()];
    for exports in [FRAMED, PLAIN] {
        let root = Root::new(exports);
        let module = unsafe { root.module() };
        let framed = FramedLookupTextMethodsModule::bind(module)
            .unwrap()
            .create();
        let plain = PlainLookupTextMethodsModule::bind(module).unwrap().create();
        assert_eq!(framed.lookup("x", Framed(42), "y"), 44);
        assert_eq!(plain.lookup("x", 42, "y"), 44);
    }
}
