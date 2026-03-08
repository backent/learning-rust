// Phase 3 — JSON data source
//
// Learning concepts:
// - `std::fs::read_to_string` — read a file into a String
// - `serde_json::from_str` — parse JSON text into Rust structs
// - Implementing the same trait (`DataSource`) for a different struct

use crate::{Record, error::DataError};
use super::DataSource;

/// A data source that reads records from a JSON file on disk.
///
/// The JSON file must be an array of objects with the keys:
/// `id` (number), `name` (string), `value` (number).
///
/// Example:
/// ```json
/// [
///   {"id": 1, "name": "temperature", "value": 23.5}
/// ]
/// ```
pub struct JsonSource {
    path: String,
}

impl JsonSource {
    pub fn new(path: String) -> Self {
        Self { path }
    }
}

impl DataSource for JsonSource {
    fn name(&self) -> &str {
        &self.path
    }

    fn load(&self) -> Result<Vec<Record>, DataError> {
        // Read the entire file into a String.
        // `?` converts `std::io::Error` → `DataError::Io` automatically.
        let contents = std::fs::read_to_string(&self.path)?;

        // Parse the JSON string into `Vec<Record>`.
        // `?` converts `serde_json::Error` → `DataError::Json` automatically.
        let records: Vec<Record> = serde_json::from_str(&contents)?;

        Ok(records)
    }
}
