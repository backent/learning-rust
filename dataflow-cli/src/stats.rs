// Phase 2 & 3 — Stats module
//
// Learning concepts:
// - Borrowing: functions receive `&[Record]`, not owned `Vec<Record>`
// - Iterators: `.map()`, `.fold()`, `.min_by()`, `.max_by()`
// - `Option<T>`: what if the slice is empty?

use crate::Record;

/// Aggregated statistics over the `value` field of a record slice.
pub struct Stats {
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub average: f64,
    pub sum: f64,
}

/// Compute statistics for a slice of records.
///
/// Returns `None` if the slice is empty (there is nothing to compute).
///
/// # Examples
/// ```
/// use dataflow_cli::{Record, stats::compute};
/// let records = vec![
///     Record { id: 1, name: "a".into(), value: 10.0 },
///     Record { id: 2, name: "b".into(), value: 20.0 },
/// ];
/// let s = compute(&records).unwrap();
/// assert_eq!(s.count, 2);
/// assert_eq!(s.average, 15.0);
/// ```
pub fn compute(records: &[Record]) -> Option<Stats> {
    if records.is_empty() {
        return None;
    }

    // .iter() gives us references &Record — no data is copied.
    // .map(|r| r.value) extracts just the f64 field.
    let values: Vec<f64> = records.iter().map(|r| r.value).collect();

    // fold accumulates a running total, starting at 0.0.
    let sum = values.iter().fold(0.0_f64, |acc, &v| acc + v);
    let count = values.len();
    let average = sum / count as f64;

    // f64 doesn't implement Ord (because NaN), so we use partial_cmp.
    let min = values
        .iter()
        .copied()
        .reduce(f64::min)
        .unwrap_or(f64::NAN);

    let max = values
        .iter()
        .copied()
        .reduce(f64::max)
        .unwrap_or(f64::NAN);

    Some(Stats { count, min, max, average, sum })
}

/// Print stats to stdout in a formatted block.
pub fn print_stats(stats: &Stats) {
    println!("Count:   {}", stats.count);
    println!("Min:     {:.1}", stats.min);
    println!("Max:     {:.1}", stats.max);
    println!("Average: {:.1}", stats.average);
    println!("Sum:     {:.1}", stats.sum);
}

// ─── Unit tests ──────────────────────────────────────────────────────────────
// Tests live inside the module they test, behind `#[cfg(test)]`.
// They are compiled only when running `cargo test`.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Record;

    fn sample() -> Vec<Record> {
        vec![
            Record { id: 1, name: "a".into(), value: 10.0 },
            Record { id: 2, name: "b".into(), value: 20.0 },
            Record { id: 3, name: "c".into(), value: 30.0 },
        ]
    }

    #[test]
    fn test_count() {
        let s = compute(&sample()).unwrap();
        assert_eq!(s.count, 3);
    }

    #[test]
    fn test_sum() {
        let s = compute(&sample()).unwrap();
        assert_eq!(s.sum, 60.0);
    }

    #[test]
    fn test_average() {
        let s = compute(&sample()).unwrap();
        assert_eq!(s.average, 20.0);
    }

    #[test]
    fn test_min_max() {
        let s = compute(&sample()).unwrap();
        assert_eq!(s.min, 10.0);
        assert_eq!(s.max, 30.0);
    }

    #[test]
    fn test_empty_returns_none() {
        assert!(compute(&[]).is_none());
    }
}
