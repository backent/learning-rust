// Phase 5 — Library crate
//
// Learning concepts:
// - Splitting a project into `lib.rs` (public API) + `main.rs` (binary)
// - `pub` visibility: what is exposed to callers of this library
// - `use` imports: bring names into scope
// - `serde` derive macros: auto-generate serialization code

pub mod error;
pub mod sources;
pub mod stats;
pub mod transform;

// Re-export the most commonly used types at the crate root for convenience.
// Callers can write `use dataflow_cli::Record` instead of
// `use dataflow_cli::record::Record`.
pub use error::DataError;

/// A single data record in our pipeline.
///
/// `#[derive(...)]` automatically generates implementations of these traits:
/// - `Debug`        — allows `println!("{:?}", record)`
/// - `Clone`        — allows `.clone()` to make a deep copy
/// - `Serialize`    — convert to JSON/CSV (serde)
/// - `Deserialize`  — parse from JSON/CSV (serde)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Record {
    pub id: u32,
    pub name: String,
    pub value: f64,
}

/// Print a slice of records as a formatted table to stdout.
///
/// Uses left-aligned padding for clean column alignment.
pub fn print_table(records: &[Record]) {
    println!("{:<5} {:<20} Value", "ID", "Name");
    println!("{}", "-".repeat(35));
    for record in records {
        println!("{:<5} {:<20} {:.2}", record.id, record.name, record.value);
    }
}

/// Return a hardcoded Vec of sample records for quick testing.
///
/// Useful for demos and tests when no file is available.
pub fn sample_records() -> Vec<Record> {
    vec![
        Record { id: 1, name: "temperature".into(), value: 23.5 },
        Record { id: 2, name: "humidity".into(),    value: 60.2 },
        Record { id: 3, name: "pressure".into(),    value: 1013.0 },
        Record { id: 4, name: "wind_speed".into(),  value: 15.7 },
        Record { id: 5, name: "rainfall".into(),    value: 4.2 },
    ]
}
