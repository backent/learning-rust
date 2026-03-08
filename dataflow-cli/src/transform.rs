// Phase 2, 4 & 5 — Transform module
//
// Learning concepts:
// - Iterators: `.filter()`, `.map()`, `.collect()`
// - Closures: `|r| r.value >= min_value`
// - Borrowing vs. owning: why we return a new Vec instead of mutating
// - Rayon parallel iterators (Phase 4)

use crate::Record;

/// Filter records, keeping only those whose value is >= `min_value`.
///
/// Returns a new `Vec<Record>` — the originals are borrowed (`&[Record]`)
/// and cloned for the output so we don't need to own the input.
///
/// # Examples
/// ```
/// use dataflow_cli::{Record, transform::filter_by_min};
/// let records = vec![
///     Record { id: 1, name: "a".into(), value: 5.0 },
///     Record { id: 2, name: "b".into(), value: 50.0 },
/// ];
/// let result = filter_by_min(&records, 10.0);
/// assert_eq!(result.len(), 1);
/// assert_eq!(result[0].id, 2);
/// ```
pub fn filter_by_min(records: &[Record], min_value: f64) -> Vec<Record> {
    // `.iter()` → reference iterator, no ownership transfer
    // `.filter()` → keep only items matching the predicate
    // `.cloned()` → clone each &Record into an owned Record
    // `.collect()` → gather results into a Vec<Record>
    records.iter().filter(|r| r.value >= min_value).cloned().collect()
}

/// Filter records, keeping only those whose value is <= `max_value`.
pub fn filter_by_max(records: &[Record], max_value: f64) -> Vec<Record> {
    records.iter().filter(|r| r.value <= max_value).cloned().collect()
}

/// Apply a multiplier to every record's value, returning transformed copies.
///
/// Uses `rayon`'s `par_iter()` for parallel processing (Phase 4).
pub fn scale_values(records: &[Record], factor: f64) -> Vec<Record> {
    use rayon::prelude::*;

    // `par_iter()` is a drop-in parallel replacement for `.iter()`.
    // Rayon automatically splits the work across CPU cores.
    records
        .par_iter()
        .map(|r| Record {
            id: r.id,
            name: r.name.clone(),
            value: r.value * factor,
        })
        .collect()
}

/// Search records by name (case-insensitive substring match).
pub fn search_by_name<'a>(records: &'a [Record], query: &str) -> Vec<&'a Record> {
    // Note the lifetime `'a`: the returned references live as long as `records`.
    let query_lower = query.to_lowercase();
    records.iter().filter(|r| r.name.to_lowercase().contains(&query_lower)).collect()
}

// ─── Unit tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Record;

    fn sample() -> Vec<Record> {
        vec![
            Record { id: 1, name: "low".into(), value: 5.0 },
            Record { id: 2, name: "mid".into(), value: 50.0 },
            Record { id: 3, name: "high".into(), value: 500.0 },
        ]
    }

    #[test]
    fn test_filter_by_min() {
        let result = filter_by_min(&sample(), 50.0);
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|r| r.value >= 50.0));
    }

    #[test]
    fn test_filter_by_max() {
        let result = filter_by_max(&sample(), 50.0);
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|r| r.value <= 50.0));
    }

    #[test]
    fn test_filter_empty_result() {
        let result = filter_by_min(&sample(), 9999.0);
        assert!(result.is_empty());
    }

    #[test]
    fn test_scale_values() {
        let result = scale_values(&sample(), 2.0);
        assert_eq!(result[0].value, 10.0);
        assert_eq!(result[1].value, 100.0);
    }

    #[test]
    fn test_search_by_name() {
        // The Vec must be bound to a variable so it lives long enough for
        // the references returned by search_by_name to remain valid.
        // This is a great example of Rust's lifetime rules in action!
        let data = sample();
        let result = search_by_name(&data, "hi");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].name, "high");
    }

    #[test]
    fn test_search_case_insensitive() {
        let data = sample();
        let result = search_by_name(&data, "LOW");
        assert_eq!(result.len(), 1);
    }
}
