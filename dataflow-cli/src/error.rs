// Phase 3 — Error Handling & Traits
//
// Learning concepts:
// - Custom error types with `thiserror`
// - The `#[derive]` attribute
// - `Result<T, E>` as a return type
//
// In Rust there are no exceptions. Every error is a value of type `Result`.
// `thiserror` is a popular crate that generates `Display` and `Error`
// trait implementations from simple annotations — no boilerplate needed.

use thiserror::Error;

/// All errors that can occur in dataflow-cli.
///
/// Each variant represents a different failure mode.
/// The `#[error("...")]` attribute defines the human-readable message.
#[derive(Debug, Error)]
pub enum DataError {
    /// Wraps std::io::Error — the `#[from]` attr auto-converts it with `?`.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Wraps csv::Error from the csv crate.
    #[error("CSV parse error: {0}")]
    Csv(#[from] csv::Error),

    /// Wraps serde_json::Error for JSON parsing failures.
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),

    /// Wraps reqwest::Error for HTTP failures.
    #[error("HTTP request error: {0}")]
    Http(#[from] reqwest::Error),

    /// A custom error for domain-level problems (e.g. empty dataset).
    #[error("{0}")]
    Custom(String),
}
