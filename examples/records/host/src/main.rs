//! Load either plugin and call the same instance twice through the shared trait.
use record_api::{Record, RecordProcessor, RecordProcessorModule};

fn run(processor: &mut dyn RecordProcessor) {
    for prefix in ["First / ", "Second / "] {
        let report = processor
            .process(
                prefix,
                Record {
                    title: "example".into(),
                    tags: vec!["original".into()],
                    samples: vec![1, 2, 3],
                },
                vec!["host".into()],
                1,
            )
            .unwrap();
        println!("{report:?}");
    }
}
fn main() {
    let path = std::env::args_os()
        .nth(1)
        .expect("usage: record-host <plugin.so>");
    // Load a trusted plugin implementing the TraitPort bootstrap contract.
    let library = unsafe { traitport::Library::open(path) }.unwrap();
    let module = RecordProcessorModule::bind(library.module()).unwrap();
    let mut processor = module.create();
    run(&mut processor);
}
