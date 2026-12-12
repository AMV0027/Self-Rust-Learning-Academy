# Module 06: Iterators, Closures, and Functional Patterns (L2: Intermediate)

## Overview

If you use `.map()`, `.filter()`, and `.reduce()` in JavaScript, Rust's **closures** and **iterators** will feel familiar—with one huge performance advantage: Rust iterators are **lazy** and compile down to **zero-cost abstractions** (no intermediate heap allocations, often as fast as hand-written C loops).

---

## Learning Objectives

By the end of this module, you will be able to:
- Write closures (`|x| x + 1`) and understand how they capture their environment (`Fn`, `FnMut`, `FnOnce`).
- Use `move ||` closures when transferring ownership (essential for threads and callbacks).
- Choose between `.iter()`, `.iter_mut()`, and `.into_iter()`.
- Chain lazy iterator adapters (`map`, `filter`, `filter_map`, `enumerate`, `flat_map`) and consumers (`collect`, `fold`, `sum`, `find`, `any`, `all`).
- Implement the `Iterator` trait for a custom type.

---

## Prerequisites

- [Module 05: Generics, Traits, and Lifetimes](../05-generics-traits-and-lifetimes/README.md)

---

## Concept Explanations

### 1. Closures & The Three `Fn` Traits
Unlike JS arrow functions (which always capture by reference in a heap closure), Rust closures automatically pick the least-restrictive capture mode:
1. **`Fn`:** Borrows captured variables immutably (`&T`). Can be called multiple times concurrently.
2. **`FnMut`:** Borrows captured variables mutably (`&mut T`). Can be called multiple times sequentially.
3. **`FnOnce`:** Takes ownership of captured variables (`T`) and moves/consumes them. Can only be called **once**.

> Note: Every `Fn` also implements `FnMut` and `FnOnce`. Every `FnMut` also implements `FnOnce`.

### 2. Lazy Iterators vs. JavaScript Array Methods
In JavaScript:
```js
const result = items.filter(x => x > 0).map(x => x * 2); // Allocates 2 intermediate arrays!
```
In Rust:
```rust
let result: Vec<i32> = items.iter().filter(|&&x| x > 0).map(|&x| x * 2).collect();
```
Nothing executes until `.collect()` pulls items through the pipeline one at a time—**zero intermediate allocations**.

### 3. `.iter()` vs. `.iter_mut()` vs. `.into_iter()`
- `v.iter()` -> yields `&T` (borrows `v`)
- `v.iter_mut()` -> yields `&mut T` (mutably borrows `v`)
- `v.into_iter()` -> yields `T` (**consumes/moves** `v`)

### 4. Common Compiler Errors & How to Fix Them

#### Error `E0282`: Type annotations needed (for `.collect()`)
```text
error[E0282]: type annotations needed
 --> src/main.rs:2:9
  |
2 |     let doubled = nums.iter().map(|x| x * 2).collect();
  |         ^^^^^^^                              ------- type must be known at this point
```
**Why:** `.collect()` can produce a `Vec`, `HashSet`, `String`, or even `Result<Vec<_>, _>`.
**Fix:** Annotate the variable (`let doubled: Vec<i32> = ...`) or use the turbofish (`collect::<Vec<_>>()`).

---

## Code Examples

### Example 1: `filter_map` & `fold`
```rust
fn main() {
    let inputs = ["10", "invalid", "25", "5"];
    let total: i32 = inputs
        .iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .sum();
    println!("Sum of valid numbers: {total}");
}
```
**Expected Output:**
```text
Sum of valid numbers: 40
```

---

## Runnable Exercises

```bash
cd modules/06-iterators-closures-and-functional-patterns/lab-01-log-processor
cargo run
cargo test
```

**Expected Output (`cargo run`):**
```text
Error count: 2
Errors: ["DB connection failed", "Timeout on /api/users"]
```

Complete [Lab 01: Log Stream Processor](lab-01-log-processor/README.md).

---

## Independent Assignments

1. Write `sum_even_squares(nums: &[i32]) -> i32` using `.iter()`, `.filter()`, `.map()`, and `.sum()`.
2. Implement a `Countdown` struct (`start: u32`) that implements `Iterator<Item = u32>` counting down to `1`.

## Challenge Problems

- Group log lines by severity (`"INFO"`, `"WARN"`, `"ERROR"`) into a `HashMap<&str, Vec<&str>>` using `.fold(HashMap::new(), |mut acc, line| { ... })`.

## Acceptance Criteria

- Idiomatic iterator pipelines instead of manual index loops (`for i in 0..vec.len()`).
- `cargo test` and `cargo clippy` pass with zero warnings.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. Why do Rust iterators do nothing until a consumer like `.collect()` or `.count()` is called?
2. What is the difference between `Fn`, `FnMut`, and `FnOnce`?
3. When would you use `.into_iter()` instead of `.iter()`?

### 2. Code-Reading Exercise
What does `s.parse::<i32>().ok()` return, and why does it pair so cleanly with `.filter_map(...)`?

### 3. Debugging Exercise
Fix the compiler error:
```rust
fn main() {
    let nums = vec![1, 2, 3];
    let doubled = nums.iter().map(|x| x * 2).collect();
    println!("{doubled:?}");
}
```

### 4. Implementation Task
Write `first_error_line(logs: &str) -> Option<(usize, &str)>` returning the 1-based line number and message of the first `"ERROR: "` line using `.lines().enumerate().find_map(...)`.

### 5. Final Practical Assessment
Complete all tasks in [Lab 01](lab-01-log-processor/README.md) and **Project 02: Mini Grep CLI** (`projects/02-mini-grep-cli/README.md`).

---

## Official Documentation References

- [The Rust Book — Ch. 13: Functional Language Features](https://doc.rust-lang.org/book/ch13-00-functional-features.html)
- [`std::iter::Iterator` Documentation](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
