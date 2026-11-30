//! Owned host result for this executable.
pub struct Report {
    pub id: u64,
    pub title: String,
    pub tags: Vec<String>,
    pub values: Vec<u64>,
}
