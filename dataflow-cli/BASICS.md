# 🦀 Rust Basics — Before You Start Phase 1

Read this before opening any project file. It covers everything you need
to understand the code in `src/lib.rs` and `src/main.rs`.

---

## 1. Variables

```rust
// Immutable by default — you cannot change `x` after this line
let x = 5;

// Mutable — use `mut` to allow changes
let mut count = 0;
count = count + 1;   // ok
count += 1;          // shorthand, same thing

// Constants — always immutable, must have a type, live for the whole program
const MAX_RECORDS: u32 = 1000;

// Shadowing — you can re-declare a variable with the same name
let y = 5;
let y = y * 2;       // y is now 10, the old y is gone
```

> **Why immutable by default?**
> It forces you to be intentional about what changes. Most bugs come from
> unexpected mutation — Rust makes mutation opt-in.

---

## 2. Data Types

### Integers

```rust
let a: i32  = -42;      // signed 32-bit  (can be negative)
let b: u32  = 42;       // unsigned 32-bit (never negative)
let c: i64  = 1_000_000; // underscores for readability
let d: usize = 10;      // used for indexes and lengths
```

| Type | Range | Use when |
|------|-------|----------|
| `u8` | 0 to 255 | bytes |
| `i32` | -2B to 2B | general integers |
| `u32` | 0 to 4B | IDs, counts |
| `i64` | very large | timestamps |
| `usize` | 0 to max memory | array indexes |

### Floats

```rust
let temperature: f64 = 23.5;    // 64-bit float — use this by default
let ratio: f32 = 0.5;           // 32-bit float — only if memory matters
```

### Booleans

```rust
let is_active: bool = true;
let has_data = false;           // type is inferred
```

### Characters and Strings

```rust
let letter: char = 'A';         // single character, single quotes

let greeting: &str = "hello";   // string slice — fixed, borrowed text
let name: String = String::from("Malik");  // owned, heap-allocated string

// &str vs String — the most common beginner confusion:
//   &str  = a reference to text that lives somewhere else (fast, no allocation)
//   String = owned text you can modify and pass around freely

// Convert between them:
let s: String = greeting.to_string();
let r: &str   = &name;
```

---

## 3. Functions

```rust
// Basic function — no return value (returns `()`, called "unit")
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

// Function with a return value — the last expression is returned (no semicolon)
fn add(a: i32, b: i32) -> i32 {
    a + b              // no semicolon = this is the return value
}

// Same as above, explicit return
fn multiply(a: i32, b: i32) -> i32 {
    return a * b;      // explicit return works too, but the above style is idiomatic
}

// Multiple parameters, different types
fn describe(id: u32, name: &str, value: f64) -> String {
    format!("Record {}: {} = {}", id, name, value)
}
```

> **Rule:** a block `{ ... }` without a semicolon on the last line returns that value.
> Add a semicolon and it returns `()` (nothing).

---

## 4. Control Flow

### if / else

```rust
let score = 85;

if score >= 90 {
    println!("A");
} else if score >= 80 {
    println!("B");
} else {
    println!("C");
}

// if is an expression — it can return a value
let grade = if score >= 90 { "A" } else { "B" };
```

### loop (infinite, with break)

```rust
let mut n = 0;
loop {
    n += 1;
    if n == 5 {
        break;   // exit the loop
    }
}

// loop can return a value
let result = loop {
    n += 1;
    if n == 10 {
        break n * 2;   // returns 20
    }
};
```

### while

```rust
let mut i = 0;
while i < 5 {
    println!("{}", i);
    i += 1;
}
```

### for — the most common loop in Rust

```rust
// Range loop
for i in 0..5 {            // 0, 1, 2, 3, 4  (exclusive end)
    println!("{}", i);
}

for i in 0..=5 {           // 0, 1, 2, 3, 4, 5  (inclusive end)
    println!("{}", i);
}

// Iterate over a collection
let names = vec!["Alice", "Bob", "Charlie"];
for name in &names {       // & means we borrow, not consume
    println!("{}", name);
}

// With index
for (i, name) in names.iter().enumerate() {
    println!("{}: {}", i, name);
}
```

---

## 5. Structs

```rust
// Define a struct — like a class with only data fields, no methods yet
struct Record {
    id: u32,
    name: String,
    value: f64,
}

// Create an instance
let r = Record {
    id: 1,
    name: String::from("temperature"),
    value: 23.5,
};

// Access fields with dot notation
println!("ID: {}", r.id);
println!("Name: {}", r.name);

// Mutable struct — need `mut` to change fields
let mut r2 = Record {
    id: 2,
    name: String::from("humidity"),
    value: 60.0,
};
r2.value = 61.5;   // ok because r2 is mut

// Add methods using `impl`
impl Record {
    // Associated function (like a static method) — called as Record::new(...)
    fn new(id: u32, name: &str, value: f64) -> Record {
        Record { id, name: name.to_string(), value }
    }

    // Method — takes `&self` (borrows the instance, doesn't consume it)
    fn display(&self) {
        println!("{}: {} = {}", self.id, self.name, self.value);
    }

    // Checks if the value is above a threshold
    fn is_high(&self, threshold: f64) -> bool {
        self.value > threshold
    }
}

// Using the methods
let r3 = Record::new(3, "pressure", 1013.0);
r3.display();
println!("{}", r3.is_high(100.0));   // true
```

---

## 6. Enums

```rust
// A type that can be one of several variants
enum Direction {
    North,
    South,
    East,
    West,
}

let dir = Direction::North;

// Use match to handle each variant (must be exhaustive — cover ALL cases)
match dir {
    Direction::North => println!("Going north"),
    Direction::South => println!("Going south"),
    Direction::East  => println!("Going east"),
    Direction::West  => println!("Going west"),
}

// Enums can carry data
enum Command {
    List,
    Filter { min: f64, max: f64 },
    Search(String),
}

let cmd = Command::Filter { min: 10.0, max: 100.0 };

match cmd {
    Command::List                => println!("list all"),
    Command::Filter { min, max } => println!("filter {} to {}", min, max),
    Command::Search(query)       => println!("search for {}", query),
}
```

> In `src/main.rs`, the `Commands` enum is exactly this pattern — one variant per CLI subcommand.

---

## 7. Vec — Growable Arrays

```rust
// Create an empty Vec
let mut numbers: Vec<i32> = Vec::new();

// Create with initial values using the vec! macro
let mut scores = vec![10, 20, 30, 40];

// Add to the end
scores.push(50);

// Access by index (panics if out of bounds)
let first = scores[0];

// Safe access — returns Option<&T>
let maybe = scores.get(10);   // None, index out of range

// Length
println!("{}", scores.len());

// Iterate
for s in &scores {
    println!("{}", s);
}

// Iterate with index
for (i, s) in scores.iter().enumerate() {
    println!("{}: {}", i, s);
}
```

---

## 8. match — Pattern Matching

```rust
let number = 7;

match number {
    1          => println!("one"),
    2 | 3      => println!("two or three"),     // multiple patterns
    4..=6      => println!("four to six"),       // range
    n if n > 6 => println!("greater than six, got {}", n),  // guard
    _          => println!("something else"),    // wildcard, like `default`
}

// match returns a value
let description = match number {
    1 => "one",
    _ => "other",
};

// Matching on a String
let command = String::from("list");
match command.as_str() {
    "list"   => println!("listing"),
    "stats"  => println!("stats"),
    unknown  => println!("unknown: {}", unknown),
}
```

---

## 9. println! and Formatting

```rust
let name = "Malik";
let value = 23.567_f64;
let count = 42_i32;

println!("Hello, {}!", name);              // basic substitution
println!("Value: {:.2}", value);           // 2 decimal places → 23.57
println!("Count: {:>5}", count);           // right-align in 5 chars →    42
println!("Name:  {:<10}", name);           // left-align in 10 chars → Malik
println!("Debug: {:?}", vec![1, 2, 3]);    // debug format → [1, 2, 3]

// format! builds a String instead of printing
let msg = format!("ID: {}, Name: {}", 1, name);
```

---

## 10. Option\<T\> — Values That Might Not Exist

```rust
// Option is either Some(value) or None
// There is no null in Rust — Option makes "maybe nothing" explicit

fn find_record(records: &[Record], id: u32) -> Option<&Record> {
    for record in records {
        if record.id == id {
            return Some(record);   // found it
        }
    }
    None                           // not found
}

// Using the result
let result = find_record(&records, 5);

match result {
    Some(r) => println!("Found: {}", r.name),
    None    => println!("Not found"),
}

// Shorthand with if let
if let Some(r) = find_record(&records, 5) {
    println!("Found: {}", r.name);
}

// Provide a default value
let name = result.map(|r| r.name.as_str()).unwrap_or("unknown");

// Unwrap — panics if None, only use in tests or when you're certain
let r = result.unwrap();
```

---

## Where These Appear in the Project

| Concept | File | Line to look for |
|---------|------|-----------------|
| `struct` with fields | `src/lib.rs` | `pub struct Record` |
| `Vec` with sample data | `src/lib.rs` | `fn sample_records()` |
| `for` loop over slice | `src/lib.rs` | `fn print_table()` |
| `enum` for commands | `src/main.rs` | `enum Commands` |
| `match` on subcommand | `src/main.rs` | `fn run_command()` |
| `impl` with methods | `src/stats.rs` | `pub fn compute()` |
| Iterator chaining | `src/transform.rs` | `fn filter_by_min()` |
| `Option<T>` | `src/stats.rs` | return type of `compute()` |

---

## Suggested Learning Order

1. Read this file top to bottom
2. Do the [Rustlings](https://github.com/rust-lang/rustlings) exercises for each section:
   `variables`, `functions`, `if`, `primitive_types`, `vecs`, `structs`, `enums`
3. Read [The Rust Book chapters 1–6](https://doc.rust-lang.org/book/) for deeper explanations
4. Open `src/lib.rs` — you should now understand every line
5. Start Phase 1 of the project
