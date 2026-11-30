//! Exercise trait dispatch and owned value lifetimes against two real cdylibs.
use traitport::{interface, AbiValue, Library};
use record_api::{Record, RecordProcessor, RecordProcessorModule};

const RECORD_PLUGIN_IMAGE: &str = env!("CARGO_CDYLIB_FILE_RECORD_PLUGIN_record_plugin");
const RECORD_ALTERNATIVE_IMAGE: &str =
    env!("CARGO_CDYLIB_FILE_RECORD_ALTERNATIVE_record_alternative");

fn record() -> Record {
    Record {
        title: "sample\0€🙂".into(),
        tags: vec![String::new(), "sensor".into()],
        samples: vec![i64::MIN, 0, i64::MAX],
    }
}
fn generic_source<T: RecordProcessor>(value: &T) -> String {
    value.source()
}

#[test]
fn host_trait_handles_records_strings_vectors_and_replacement() {
    for (image, source, expected_prefixes) in [
        (RECORD_PLUGIN_IMAGE, "first", &["second/"][..]),
        (
            RECORD_ALTERNATIVE_IMAGE,
            "replacement",
            &["first/", "second/"][..],
        ),
    ] {
        let report;
        let followup_report;
        let values;
        {
            let library = unsafe { Library::open(image) }.unwrap();
            let module = RecordProcessorModule::bind(library.module()).unwrap();
            let mut proxy = module.create();
            assert_eq!(generic_source(&proxy), source);
            let processor: &mut dyn RecordProcessor = &mut proxy;
            assert_eq!(
                processor.summarize(&record(), &["a".into(), "β".into()]),
                "sample\0€🙂:3:a|β"
            );
            assert_eq!(processor.summarize(&record(), &[]), "sample\0€🙂:3:");
            assert!(processor.echo(String::new(), vec![]).is_empty());
            assert_eq!(processor.optional(None), None);
            assert_eq!(processor.optional(Some(record())), Some(record()));
            let error = processor.process("", record(), vec![], 0).unwrap_err();
            assert_eq!(error.code, 1);
            assert_eq!(error.message, "repeat must be positive");
            report = processor
                .process("first/", record(), vec!["extra".into()], 2)
                .unwrap();
            assert_eq!(report.sequence, 1);
            followup_report = processor.process("second/", record(), vec![], 1).unwrap();
            values = processor.echo("suffix".into(), vec![record(), record()]);
            assert_eq!(values.len(), 2);
            // Boxed trait objects use the same plugin-owned implementation.
            let boxed: Box<dyn RecordProcessor + '_> = Box::new(module.create());
            assert_eq!(boxed.source(), source);
        }
        // Both object and library are gone. All returned data belongs to the host.
        assert_eq!(report.source, source);
        assert_eq!(report.records[0].title, "first/sample\0€🙂");
        assert_eq!(report.records[0].tags, ["", "sensor", "extra"]);
        assert_eq!(report.records[0].samples, [i64::MIN, 0, i64::MAX]);
        assert_eq!(report.batches, vec![vec!["first/"], vec!["first/"]]);
        assert_eq!(followup_report.sequence, 2);
        assert_eq!(followup_report.batches.len(), 1);
        assert_eq!(followup_report.batches[0], expected_prefixes);
        assert_eq!(values[1].title, "sample\0€🙂suffix");
    }
}

// Independently declare the entire host contract. Only a nested field differs.
#[allow(dead_code)]
mod incompatible {
    use super::*;
    use record_api::{Failure, Report};
    #[derive(AbiValue)]
    pub struct Record {
        pub title: String,
        pub tags: Vec<String>,
        pub samples: Vec<u32>,
    }
    #[interface(id = "org.traitport.examples.records", version = 1)]
    pub trait RecordProcessor {
        fn process(
            &mut self,
            prefix: &str,
            record: Record,
            extra: Vec<String>,
            repeat: u32,
        ) -> Result<Report, Failure>;
        fn summarize(&self, record: &Record, labels: &[String]) -> String;
        fn echo(&self, text: String, values: Vec<Record>) -> Vec<Record>;
        fn source(&self) -> String;
        fn optional(&self, record: Option<Record>) -> Option<Record>;
    }
}
#[test]
fn rejects_incompatible_nested_field_before_creating_an_object() {
    let library = unsafe { Library::open(RECORD_PLUGIN_IMAGE) }.unwrap();
    assert!(incompatible::RecordProcessorModule::bind(library.module()).is_err());
}
