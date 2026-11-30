//! Public business contract shared by the host and independently built plugins.
#![no_std]
extern crate alloc;
use alloc::{string::String, vec::Vec};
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

#[derive(AbiValue, Debug, PartialEq)]
pub struct Failure {
    pub code: u32,
    pub message: String,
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
