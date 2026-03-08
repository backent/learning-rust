// Phase 5 — Benchmarks with criterion
//
// Learning concepts:
// - `criterion` crate: statistical benchmarking
// - `black_box`: prevents the compiler from optimizing away benchmark code
// - How to measure performance of pure functions
//
// Run with: cargo bench
// Results appear in target/criterion/

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use dataflow_cli::{sample_records, stats, transform, Record};

/// Generate a larger dataset for benchmarking.
fn large_dataset(n: usize) -> Vec<Record> {
    (1..=n)
        .map(|i| Record {
            id: i as u32,
            name: format!("sensor_{}", i),
            value: (i as f64) * 1.23,
        })
        .collect()
}

fn bench_filter(c: &mut Criterion) {
    let records = large_dataset(10_000);

    c.bench_function("filter_by_min 10k records", |b| {
        b.iter(|| {
            // `black_box` tells the compiler "treat this as if it has side effects"
            // so it won't eliminate the computation as dead code.
            transform::filter_by_min(black_box(&records), black_box(5000.0))
        });
    });
}

fn bench_stats(c: &mut Criterion) {
    let records = large_dataset(10_000);

    c.bench_function("compute stats 10k records", |b| {
        b.iter(|| stats::compute(black_box(&records)));
    });
}

fn bench_scale_parallel(c: &mut Criterion) {
    let records = large_dataset(10_000);

    c.bench_function("scale_values parallel 10k records", |b| {
        b.iter(|| transform::scale_values(black_box(&records), black_box(2.0)));
    });
}

fn bench_sample_records(c: &mut Criterion) {
    c.bench_function("sample_records creation", |b| {
        b.iter(sample_records);
    });
}

criterion_group!(
    benches,
    bench_filter,
    bench_stats,
    bench_scale_parallel,
    bench_sample_records
);
criterion_main!(benches);
