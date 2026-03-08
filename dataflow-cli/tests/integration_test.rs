// Phase 5 — Integration tests
//
// Learning concepts:
// - Integration tests live in `tests/` and test the public library API
// - They compile as a separate crate, so they can only use `pub` items
// - `#[test]` marks a function as a test
// - `assert_eq!` panics (fails the test) if the two values differ

use dataflow_cli::{
    sample_records,
    sources::{csv::CsvSource, json::JsonSource, DataSource},
    stats, transform,
};
use std::io::Write;
use tempfile::NamedTempFile;

// ─── Helper ──────────────────────────────────────────────────────────────────

/// Write content to a temp file and return the path as a String.
/// The file is deleted when `NamedTempFile` is dropped.
fn write_temp_csv(content: &str) -> NamedTempFile {
    let mut f = NamedTempFile::new().expect("failed to create temp file");
    f.write_all(content.as_bytes()).expect("failed to write");
    f
}

fn write_temp_json(content: &str) -> NamedTempFile {
    let mut f = NamedTempFile::new().expect("failed to create temp file");
    f.write_all(content.as_bytes()).expect("failed to write");
    f
}

// ─── CSV source tests ─────────────────────────────────────────────────────────

#[test]
fn test_csv_loads_records() {
    let csv_data = "id,name,value\n1,temperature,23.5\n2,humidity,60.2\n";
    let file = write_temp_csv(csv_data);

    let source = CsvSource::new(file.path().to_str().unwrap().to_string());
    let records = source.load().expect("should load without error");

    assert_eq!(records.len(), 2);
    assert_eq!(records[0].id, 1);
    assert_eq!(records[0].name, "temperature");
    assert!((records[0].value - 23.5).abs() < 0.001);
}

#[test]
fn test_csv_missing_file_returns_error() {
    let source = CsvSource::new("/nonexistent/path/file.csv".to_string());
    assert!(source.load().is_err());
}

// ─── JSON source tests ────────────────────────────────────────────────────────

#[test]
fn test_json_loads_records() {
    let json_data = r#"[{"id":1,"name":"temp","value":42.0}]"#;
    let file = write_temp_json(json_data);

    let source = JsonSource::new(file.path().to_str().unwrap().to_string());
    let records = source.load().expect("should load without error");

    assert_eq!(records.len(), 1);
    assert_eq!(records[0].value, 42.0);
}

#[test]
fn test_json_invalid_format_returns_error() {
    let file = write_temp_json("not valid json at all!!");
    let source = JsonSource::new(file.path().to_str().unwrap().to_string());
    assert!(source.load().is_err());
}

// ─── Filter integration tests ─────────────────────────────────────────────────

#[test]
fn test_filter_pipeline_csv_to_result() {
    let csv_data = "id,name,value\n1,low,5.0\n2,mid,50.0\n3,high,500.0\n";
    let file = write_temp_csv(csv_data);

    let source = CsvSource::new(file.path().to_str().unwrap().to_string());
    let records = source.load().unwrap();

    let filtered = transform::filter_by_min(&records, 50.0);
    assert_eq!(filtered.len(), 2);
    assert!(filtered.iter().all(|r| r.value >= 50.0));
}

// ─── Stats integration tests ──────────────────────────────────────────────────

#[test]
fn test_stats_from_sample_data() {
    let records = sample_records();
    let s = stats::compute(&records).expect("stats should be Some for non-empty data");

    assert_eq!(s.count, 5);
    assert!(s.min < s.max);
    assert!(s.average > 0.0);
}

#[test]
fn test_stats_single_record() {
    use dataflow_cli::Record;
    let records = vec![Record { id: 1, name: "x".into(), value: 42.0 }];
    let s = stats::compute(&records).unwrap();
    assert_eq!(s.min, 42.0);
    assert_eq!(s.max, 42.0);
    assert_eq!(s.average, 42.0);
}

// ─── Transform integration tests ─────────────────────────────────────────────

#[test]
fn test_scale_then_filter() {
    // Demonstrates composing transforms — this is normal iterator chaining in Rust.
    let records = sample_records();
    // Double all values, then keep only those >= 100
    let scaled = transform::scale_values(&records, 2.0);
    let filtered = transform::filter_by_min(&scaled, 100.0);

    // Original: 23.5, 60.2, 1013.0, 15.7, 4.2
    // Scaled x2: 47.0, 120.4, 2026.0, 31.4, 8.4
    // >= 100: 120.4, 2026.0 → 2 records
    assert_eq!(filtered.len(), 2);
}
