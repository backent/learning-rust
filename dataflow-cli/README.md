# 🦀 dataflow-cli — Rust Zero to Hero

A command-line data pipeline tool built as a structured Rust learning project.
Each phase of the codebase maps directly to a set of Rust concepts — read the
source files alongside this guide.

---

## Quick Start

```bash
cd dataflow-cli
cargo run -- --help
cargo run -- list
cargo run -- stats
cargo run -- filter --min-value 20.0
cargo run -- search wind
cargo run -- scale 2.0
```

---

## Project Structure

```
dataflow-cli/
├── Cargo.toml                  # All dependencies, annotated by phase
├── data/
│   ├── records.csv             # Sample CSV data (10 records)
│   └── records.json            # Sample JSON data (5 records)
├── src/
│   ├── main.rs                 # CLI entry point (Phase 5 — clap + tokio)
│   ├── lib.rs                  # Public library API + Record struct
│   ├── error.rs                # Custom error type (Phase 3)
│   ├── stats.rs                # Aggregations: count, min, max, avg (Phase 2)
│   ├── transform.rs            # filter, scale, search (Phase 2 & 4)
│   └── sources/
│       ├── mod.rs              # DataSource trait + factory (Phase 3)
│       ├── csv.rs              # CsvSource (Phase 2)
│       ├── json.rs             # JsonSource (Phase 3)
│       └── http.rs             # HttpSource — async reqwest (Phase 4)
├── tests/
│   └── integration_test.rs    # 8 integration tests (Phase 5)
└── benches/
    └── pipeline_bench.rs      # criterion benchmarks (Phase 5)
```

---

## All Commands

### `list` — display records as a table

```bash
cargo run -- list
cargo run -- --source data/records.csv list
cargo run -- --source data/records.json list
cargo run -- --source data/records.json --output json list
```

### `stats` — aggregate statistics

```bash
cargo run -- stats
cargo run -- --source data/records.csv stats
```

Output:
```
Count:   10
Min:     4.2
Max:     1013.0
Average: 166.4
Sum:     1664.2
```

### `filter` — keep records by value range

```bash
cargo run -- filter --min-value 20.0
cargo run -- filter --min-value 10.0 --max-value 100.0
cargo run -- --source data/records.csv filter --min-value 50.0
```

### `search` — find records by name

```bash
cargo run -- search wind
cargo run -- search TEMP          # case-insensitive
cargo run -- --source data/records.csv search pressure
```

### `scale` — multiply all values (runs in parallel with rayon)

```bash
cargo run -- scale 2.0
cargo run -- --source data/records.csv scale 0.5 --output json
```

---

## Source Types

| Flag | Example | Format |
|------|---------|--------|
| *(omitted)* | `cargo run -- list` | Built-in sample data |
| `--source file.csv` | `--source data/records.csv` | CSV with header row |
| `--source file.json` | `--source data/records.json` | JSON array of objects |
| `--source https://...` | `--source https://api.example.com/data` | Remote JSON array |

CSV format:
```csv
id,name,value
1,temperature,23.5
```

JSON format:
```json
[
  {"id": 1, "name": "temperature", "value": 23.5}
]
```

---

## Output Formats

```bash
# Default: formatted table
cargo run -- list

# JSON array (pipe-friendly)
cargo run -- --output json list
cargo run -- --output json filter --min-value 50.0
```

---

## Development Commands

```bash
cargo build          # compile
cargo run -- list    # run
cargo test           # run all 21 tests
cargo clippy         # lint (should show zero warnings)
cargo fmt            # format code
cargo doc --open     # generate and open documentation
cargo bench          # run criterion benchmarks
```

---

## Phase-by-Phase Learning Guide

### Phase 1 — Rust Fundamentals
**Files to read:** `src/lib.rs` (Record struct), original `main.rs` comments

**Concepts:**
- `struct` — group related data
- `Vec<T>` — growable array
- `println!` / `format!` — macros for output
- `match` — exhaustive pattern matching
- `fn` — functions with return types

**What was built:** `Record` struct, hardcoded data, `list` command, manual arg parsing.

---

### Phase 2 — Ownership, Borrowing & Iterators
**Files to read:** `src/sources/csv.rs`, `src/stats.rs`, `src/transform.rs`

**Concepts:**
- `&[Record]` vs `Vec<Record>` — borrow a slice, don't take ownership
- `.iter()` → `.filter()` → `.collect()` — iterator chaining
- `.map()`, `.fold()`, `.reduce()` — transform and accumulate
- `Option<T>` — represent "maybe a value" (e.g. stats of empty data)

**Key insight:** Functions that only *read* data should take `&[Record]`, not `Vec<Record>`.
Taking ownership is only needed when you store or return the data.

```rust
// GOOD — borrows, no data moved
fn compute(records: &[Record]) -> Option<Stats> { ... }

// UNNECESSARY — takes ownership for no reason
fn compute(records: Vec<Record>) -> Option<Stats> { ... }
```

---

### Phase 3 — Error Handling & Traits
**Files to read:** `src/error.rs`, `src/sources/mod.rs`, `src/sources/json.rs`

**Concepts:**
- `Result<T, E>` — every error is a value, no exceptions
- `?` operator — propagate errors up the call stack automatically
- `trait` — define shared behaviour across different types
- `Box<dyn Trait>` — trait object: pick implementation at runtime
- `thiserror` — derive `Display` + `From` conversions on error enums

**Key insight:** The `?` operator is shorthand for:
```rust
// This:
let records = loader.load()?;

// Is equivalent to:
let records = match loader.load() {
    Ok(r)  => r,
    Err(e) => return Err(e.into()),
};
```

**The DataSource trait:**
```rust
trait DataSource {
    fn load(&self) -> Result<Vec<Record>, DataError>;
    fn name(&self) -> &str;
}
```
Both `CsvSource` and `JsonSource` implement this trait, so the rest of the
program doesn't need to know which one it's using.

---

### Phase 4 — Concurrency & Async
**Files to read:** `src/sources/http.rs`, `src/transform.rs` (`scale_values`)

**Concepts:**
- `async fn` / `.await` — non-blocking I/O
- `#[tokio::main]` — turn `main` into an async function
- `rayon::par_iter()` — parallel iteration across CPU cores
- `reqwest` — async HTTP client

**Key insight — two kinds of parallelism:**

| | Rayon | Tokio/async |
|---|---|---|
| Best for | CPU-heavy work (transform, filter) | I/O-bound work (HTTP, files) |
| How it works | Thread pool | Single-threaded event loop |
| Syntax | `par_iter()` | `async fn` + `.await` |

```rust
// Rayon — CPU parallel transform
records.par_iter().map(|r| transform(r)).collect()

// Async — wait for HTTP without blocking the thread
let response = reqwest::get(&url).await?;
```

---

### Phase 5 — Testing, Benchmarks & Polish
**Files to read:** `src/stats.rs` (unit tests), `tests/integration_test.rs`, `benches/pipeline_bench.rs`

**Concepts:**
- `#[test]` — mark a function as a unit test
- `#[cfg(test)]` — only compile test code when running `cargo test`
- Integration tests in `tests/` — test the public API as an external user would
- `criterion` — statistically rigorous benchmarking
- `clap` derive — define CLI args as structs, generate `--help` automatically
- `tracing` — structured logging (better than `println!` for real tools)
- `lib.rs` + `main.rs` split — expose a library API alongside the binary

**Running tests:**
```bash
cargo test                          # all tests
cargo test stats                    # only tests with "stats" in the name
cargo test -- --nocapture           # show println! output from tests
```

**Writing a unit test:**
```rust
#[cfg(test)]
mod tests {
    use super::*;      // import everything from the parent module

    #[test]
    fn test_filter_keeps_high_values() {
        let records = vec![
            Record { id: 1, name: "low".into(),  value: 5.0 },
            Record { id: 2, name: "high".into(), value: 500.0 },
        ];
        let result = filter_by_min(&records, 100.0);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].name, "high");
    }
}
```

---

## Common Compiler Errors & What They Mean

### "value moved here"
```
error[E0382]: borrow of moved value
```
You passed a value to a function and then tried to use it again.
**Fix:** either borrow (`&records`) or clone (`.clone()`).

### "temporary value dropped while borrowed"
```
error[E0716]: temporary value dropped while borrowed
```
You borrowed a value that was immediately dropped.
**Fix:** bind it to a `let` so it lives long enough:
```rust
// BAD
let result = search_by_name(&sample(), "hi");

// GOOD
let data = sample();
let result = search_by_name(&data, "hi");
```

### "the trait bound is not satisfied"
A type doesn't implement a trait you need.
**Fix:** add `#[derive(Clone)]` / `#[derive(Debug)]` / etc., or implement the trait manually.

### "`x` does not live long enough"
A reference outlives the data it points to.
**Fix:** restructure so the owned value lives at least as long as the reference.

---

## Key Mental Models

1. **Ownership = responsibility.** One owner, always. When ownership moves, the original is gone.

2. **Borrowing = temporary read access.** Many `&T` readers OR one `&mut T` writer — never both.

3. **`Result` replaces exceptions.** Every error is a value. `?` propagates it. `match` handles it.

4. **The compiler is your pair programmer.** Read error messages carefully — they tell you exactly what to do.

5. **`clone()` is fine while learning.** Optimise later when you understand the cost.

---

## Next Steps

Once this project feels comfortable, explore:

- **[Polars](https://docs.pola.rs/)** — DataFrame library in Rust, directly useful for data engineering
- **[sqlx](https://docs.rs/sqlx)** — async SQL queries
- **[axum](https://docs.rs/axum)** — web framework built on tokio
- **[The Rust Book](https://doc.rust-lang.org/book/)** — the official guide, free online
- **[Rustlings](https://github.com/rust-lang/rustlings)** — small exercises for each concept
