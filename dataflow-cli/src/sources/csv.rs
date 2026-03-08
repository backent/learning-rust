// Phase 2 & 3 — CSV data source
//
// Learning concepts:
// - Using external crates (`csv` crate)
// - The `?` operator: early-returns the error if Result is Err
// - Implementing a trait for a struct
// - `serde` Deserialize: auto-parse CSV rows into structs

use crate::{Record, error::DataError};
use super::DataSource;

/// A data source that reads records from a CSV file on disk.
pub struct CsvSource {
    /// The file path to read from.
    path: String,
}

impl CsvSource {
    /// Create a new CsvSource pointing at the given file path.
    pub fn new(path: String) -> Self {
        // `Self` refers to the current struct type — same as writing `CsvSource { path }`
        Self { path }
    }
}

impl DataSource for CsvSource {
    fn name(&self) -> &str {
        // Return a reference to the inner string — lifetime tied to `self`.
        &self.path
    }

    fn load(&self) -> Result<Vec<Record>, DataError> {
        // `csv::Reader::from_path` returns a `Result` — the `?` operator
        // will return early with the error converted to `DataError::Csv`
        // (thanks to the `#[from]` annotation on our DataError enum).
        let mut reader = csv::Reader::from_path(&self.path)?;

        let mut records = Vec::new();

        // `deserialize()` uses serde to map each CSV row to a Record struct.
        // The column names in the CSV must match the field names on Record.
        for result in reader.deserialize() {
            // `result` is `Result<Record, csv::Error>` — again `?` propagates errors
            let record: Record = result?;
            records.push(record);
        }

        Ok(records) // Wrap the Vec in `Ok(...)` to satisfy `Result<Vec<Record>, _>`
    }
}
