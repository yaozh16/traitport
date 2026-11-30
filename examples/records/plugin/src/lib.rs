//! First implementation. Its state and layout are private to this shared library.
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
        if repeat == 0 {
            return Err(Failure {
                code: 1,
                message: "repeat must be positive".into(),
            });
        }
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
    fn summarize(&self, record: &Record, labels: &[String]) -> String {
        format!(
            "{}:{}:{}",
            record.title,
            record.samples.len(),
            labels.join("|")
        )
    }
    fn echo(&self, text: String, mut values: Vec<Record>) -> Vec<Record> {
        for value in &mut values {
            value.title.push_str(&text);
        }
        values
    }
    fn source(&self) -> String {
        "first".into()
    }
    fn optional(&self, record: Option<Record>) -> Option<Record> {
        record
    }
}
traitport::export!(RecordProcessorModule => Processor);
