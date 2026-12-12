# Module 03: Error Handling and Collections (L1: Foundational)

## Overview

In JavaScript, errors are thrown as untyped exceptions (`try`/`catch`), and arrays and plain objects are used for almost everything. In Rust, **recoverable errors are explicit return values (`Result<T, E>`)**, and collections (`Vec<T>`, `String`, `HashMap<K, V>`) enforce ownership and borrowing rules.

---

## Learning Objectives

By the end of this module, you will be able to:
- Use `Vec<T>`, `String`, and `HashMap<K, V>` (including the `.entry()` API).
- Distinguish between **recoverable errors** (`Result<T, E>`) and **unrecoverable bugs** (`panic!`).
- Propagate errors cleanly with the `?` operator and `.map_err(...)`.
- Design custom error enums and implement `std::fmt::Display` and `std::error::Error`.
- Avoid `.unwrap()` in production code paths.

---

## Prerequisites

- [Module 02: Structs, Enums, and Pattern Matching](../02-structs-enums-and-pattern-matching/README.md)

---

## Concept Explanations

### 1. `Result<T, E>` & The `?` Operator vs. `try`/`catch`
In JavaScript, any function can throw an exception without its signature telling you.
In Rust:
```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```
If a function can fail, its return type is `Result<SuccessType, ErrorType>`.
The `?` operator is syntactic sugar for:
- If `Ok(val)` -> unwrap `val` and continue.
- If `Err(e)` -> convert `e` via `From::from(e)` and **return `Err(e)` early** from the current function.

```rust
fn parse_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    let port: u16 = s.trim().parse()?;
    Ok(port)
}
```

### 2. When to `panic!` vs. Return `Result`
- **Use `Result`:** Invalid user input, missing files, network timeouts, malformed JSON/CSV.
- **Use `panic!` (or `.expect("invariant reason")`):** Broken internal invariants that indicate a programmer bug, or during test assertions.

### 3. Collections & Ownership
- **`Vec<T>`:** Contiguous growable heap array. `vec.get(idx)` returns `Option<&T>` (safe!), whereas `vec[idx]` panics if out of bounds.
- **`HashMap<K, V>`:** `map.get(&key)` returns `Option<&V>`. Use `map.entry(key).or_insert(default)` to insert-or-update in a single hash lookup!

### 4. Common Compiler Errors & How to Fix Them

#### Error `E0277`: `?` couldn't convert the error type
```text
error[E0277]: `?` couldn't convert the error to `ConfigError`
```
**Why:** You used `?` on a function returning `Err(std::io::Error)` inside a function returning `Result<_, ConfigError>`, and `ConfigError` doesn't implement `From<std::io::Error>`.
**Fix:** Either implement `From<std::io::Error> for ConfigError`, or use `.map_err(ConfigError::Io)?`, or return `Result<T, Box<dyn std::error::Error>>` in prototypes/CLIs.

---

## Code Examples

### Example 1: Word Frequency Counter with `HashMap::entry`
```rust
use std::collections::HashMap;

fn word_counts(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = word_counts("rust is fast and rust is safe");
    println!("rust={}", counts.get("rust").copied().unwrap_or(0));
}
```
**Expected Output:**
```text
rust=2
```

---

## Runnable Exercises

```bash
cd modules/03-error-handling-and-collections/lab-01-config-parser
cargo run
cargo test
```

**Expected Output (`cargo run`):**
```text
Parsed config: {"host": "127.0.0.1", "port": "8080"}
Error on invalid line: InvalidFormat("missing '=' in: bad_line")
```

Complete [Lab 01: Resilient Config & CSV Parser](lab-01-config-parser/README.md).

---

## Independent Assignments

1. Write `read_positive_int(s: &str) -> Result<u32, String>` that trims `s`, parses as `u32`, and rejects `0` with a descriptive `Err`.
2. Write `merge_configs(base: &mut HashMap<String, String>, overrides: HashMap<String, String>)` where `overrides` overwrites keys in `base`.

## Challenge Problems

- Parse a multi-line CSV string into `Vec<Record>` with line-number-aware errors (`ParseError { line: usize, message: String }`).

## Acceptance Criteria

- Zero `.unwrap()` calls in library/parser logic (`.expect(...)` in tests is fine).
- `cargo test` and `cargo clippy` pass with zero warnings.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. What is the difference between `vec[10]` and `vec.get(10)`?
2. Why does `map.get("key")` return `Option<&V>` instead of `Option<V>`?
3. When should you use `Result` instead of `panic!`?

### 2. Code-Reading Exercise
What does `*counts.entry(word).or_insert(0) += 1;` do? Why is the `*` dereference operator required?

### 3. Debugging Exercise
Fix the error in this function:
```rust
fn parse_pair(s: &str) -> Result<(i32, i32), String> {
    let (a, b) = s.split_once(',').ok_or("missing comma")?;
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok((x, y))
}
```
*(Hint: `a.parse::<i32>()` returns `ParseIntError`, not `String`!)*

### 4. Implementation Task
Write `average(nums: &[i32]) -> Result<f64, &'static str>` that returns `Err("empty slice")` when `nums.is_empty()`.

### 5. Final Practical Assessment
Complete all tasks in [Lab 01](lab-01-config-parser/README.md) and **Project 01: CLI Todo Manager** (`projects/01-cli-todo-manager/README.md`).

---

## Official Documentation References

- [The Rust Book — Ch. 8: Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [The Rust Book — Ch. 9: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
