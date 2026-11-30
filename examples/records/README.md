<!-- How do I pass Rust structs through TraitPort while each plugin instance keeps its own state between calls? -->

# Pass a record to a plugin with TraitPort

This example shows how to pass Rust structs with strings and vectors between a host and a plugin through a shared trait. It also shows how a plugin can use private state from an earlier call to build its next report.

- **Shared interface** — The `record-api` crate defines `RecordProcessor`, the Rust trait shared by the host and both plugins. Its `process` method takes a `Record` input and returns either a `Report` on success or a `Failure` on error. All three are structs defined in the same crate.
- **Plugins** — Two plugins implement `RecordProcessor`. Both add a title prefix and tags to the record and return a report.
  - `record-plugin` implements the trait for the `Processor` struct. It counts successful calls and includes the current prefix in each batch of the report.
  - `record-alternative` implements the trait for the `Replacement` struct. It saves the prefixes from successful calls and includes the full history in each batch.
- **Host** — A command-line program named `record-host` takes a plugin path. It creates one instance of the selected plugin, calls `process` twice with different prefixes, and prints both reports.

The sample starts with the title `example`, the tag `original`, and the values `[1, 2, 3]`. The first call produces `First / example` and the second produces `Second / example`. Each batch in the second report from `Processor` contains only `Second / `. Each batch from `Replacement` contains both `First / ` and `Second / `.

![The host loads either record plugin, calls the same instance twice through RecordProcessor, and prints both reports.](call-flow.svg)

## Define the data and the shared trait

The host and both plugins depend on `record-api`. The crate defines `Record` for the input, `Report` for the result, and `Failure` for errors. All three derive TraitPort's `AbiValue` so they can cross the dynamic library boundary. The report contains a vector of records and a nested vector of strings. [Shared types and full trait](api/src/lib.rs)

```rust
use traitport::{interface, AbiValue};

#[derive(AbiValue, Debug, PartialEq)]
pub struct Record {
    pub title: String,
    pub tags: Vec<String>,
    pub samples: Vec<i64>,
}

#[derive(AbiValue, Debug, PartialEq)]
pub struct Report {
    pub source: String,
    pub records: Vec<Record>,
    pub batches: Vec<Vec<String>>,
    pub sequence: u64,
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

    // Other methods omitted.
}
```

In `process`, the prefix is borrowed as `&str`. The record and the extra tags are passed by value. The `#[interface]` macro generates `RecordProcessorModule` for the plugin to export an implementation and the host to bind it.

## Implement the same trait with different private state

`Processor` takes ownership of the input record, changes its title and tags, and moves it into the report. It uses `&mut self` to keep a count of successful calls. `traitport::export!` makes the implementation available to a host that loads the library. [Plugin implementation](plugin/src/lib.rs)

```rust
use record_api::{Failure, Record, RecordProcessor, RecordProcessorModule, Report};

#[derive(Default)]
struct Processor {
    calls: u64,
}

impl RecordProcessor for Processor {
    fn process(
        &mut self,
        prefix: &str,
        mut record: Record,
        extra: Vec<String>,
        repeat: u32,
    ) -> Result<Report, Failure> {
        // Validation omitted.
        self.calls += 1;
        record.title = format!("{prefix}{}", record.title);
        record.tags.extend(extra);
        Ok(Report {
            source: self.source(),
            records: vec![record],
            batches: vec![vec![prefix.into()]; repeat as usize],
            sequence: self.calls,
        })
    }

    // Other methods omitted.
}

traitport::export!(RecordProcessorModule => Processor);
```

`Replacement` keeps a vector of prefixes as private state. After adding the new prefix, it copies the history into each batch of the report and uses the history length as `sequence`. The report owns the copies, and the plugin instance keeps the original history for the next call. [Alternative implementation](alternative/src/lib.rs)

```rust
use record_api::{Failure, Record, RecordProcessor, RecordProcessorModule, Report};

#[derive(Default)]
struct Replacement {
    history: Vec<String>,
}

impl RecordProcessor for Replacement {
    fn process(
        &mut self,
        prefix: &str,
        mut record: Record,
        extra: Vec<String>,
        repeat: u32,
    ) -> Result<Report, Failure> {
        // Validation omitted.
        self.history.push(prefix.into());
        record.title = format!("{prefix}{}", record.title);
        record.tags.extend(extra);
        Ok(Report {
            source: self.source(),
            records: vec![record],
            batches: vec![self.history.clone(); repeat as usize],
            sequence: self.history.len() as u64,
        })
    }

    // Other methods omitted.
}

traitport::export!(RecordProcessorModule => Replacement);
```

## Trigger plugin-specific state changes through the shared trait

The host calls `process` twice through the same `&mut dyn RecordProcessor`. Both calls run the selected plugin's implementation on the same instance, so the second call can use the state left by the first. The host gets a `Report` from either implementation.

The host opens the selected library with `Library::open`, binds its export with `RecordProcessorModule::bind`, and calls `module.create()` to initialize the selected implementation using its `Default`. It then passes the instance to `run`. [Host implementation](host/src/main.rs)

```rust
use traitport::Library;
use record_api::{Record, RecordProcessor, RecordProcessorModule};

fn main() {
    let path = std::env::args_os()
        .nth(1)
        .expect("usage: record-host <plugin.so>");
    let library = unsafe { Library::open(path) }.unwrap();
    let module = RecordProcessorModule::bind(library.module()).unwrap();
    let mut processor = module.create();
    run(&mut processor);
}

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
```

## Try both plugins

From the repository root on Linux, build the host and both plugins. Run the same host with each compiled library.

```sh
cargo build --locked --target-dir target -p record-host -p record-plugin -p record-alternative
target/debug/record-host target/debug/librecord_plugin.so
target/debug/record-host target/debug/librecord_alternative.so
```

Both runs print reports with `sequence` values of `1` and `2`. On the second call, both plugins receive the prefix `"Second / "` and return the same updated record. Look at the second report's `batches` field to see how each plugin uses its state.

| Plugin | `batches` after the first call | `batches` after the second call |
| --- | --- | --- |
| `record-plugin` | `[["First / "]]` | `[["Second / "]]` |
| `record-alternative` | `[["First / "]]` | `[["First / ", "Second / "]]` |
