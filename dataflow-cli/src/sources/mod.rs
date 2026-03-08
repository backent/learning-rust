// Phase 3 — DataSource trait
//
// Learning concepts:
// - Traits: defining a shared interface across different types
// - Trait objects: `Box<dyn DataSource>` — dynamic dispatch at runtime
// - Generics vs trait objects: generics are resolved at compile-time (faster),
//   trait objects at runtime (more flexible)

pub mod csv;
pub mod json;
pub mod http;

use crate::{Record, error::DataError};

/// A pluggable data source that can load a list of records.
///
/// Any struct that implements this trait can be used interchangeably.
/// This is Rust's way of achieving polymorphism — similar to an interface
/// in Java or a protocol in Swift.
pub trait DataSource {
    /// Load all records from this source.
    ///
    /// Returns `Result<Vec<Record>, DataError>` — either success or a typed error.
    /// The `?` operator in callers will propagate errors automatically.
    fn load(&self) -> Result<Vec<Record>, DataError>;

    /// A human-readable name for this source (used in log messages).
    fn name(&self) -> &str;
}

/// Create a `DataSource` from a string identifier.
///
/// This is a factory function — it returns a `Box<dyn DataSource>` because
/// the concrete type is only known at runtime (based on the `source` string).
///
/// `Box<dyn DataSource>` = "a heap-allocated value of some type that
/// implements DataSource". The `dyn` keyword means dynamic dispatch.
pub fn from_str(source: &str) -> Result<Box<dyn DataSource>, DataError> {
    if source.starts_with("http://") || source.starts_with("https://") {
        Ok(Box::new(http::HttpSource::new(source.to_string())))
    } else if source.ends_with(".json") {
        Ok(Box::new(json::JsonSource::new(source.to_string())))
    } else if source.ends_with(".csv") {
        Ok(Box::new(csv::CsvSource::new(source.to_string())))
    } else {
        Err(DataError::Custom(format!(
            "Cannot determine source type from '{}'. Use .csv, .json, or http(s)://",
            source
        )))
    }
}
