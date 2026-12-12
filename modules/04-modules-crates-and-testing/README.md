# Module 04: Modules, Crates, and Testing (L2: Intermediate)

## Overview

As Rust projects grow beyond a single file, you organize code into **crates** (a library crate `src/lib.rs` plus an optional binary crate `src/main.rs`) and **modules** (`mod`), control visibility with `pub`, and write automated **unit**, **integration**, and **doc tests**.

---

## Learning Objectives

By the end of this module, you will be able to:
- Separate business logic (`src/lib.rs`) from the CLI/app entrypoint (`src/main.rs`).
- Declare submodules (`mod foo;`, `pub mod foo;`) and import items with `use`, `crate::`, and `super::`.
- Control encapsulation using `pub`, `pub(crate)`, and private-by-default fields.
- Write **unit tests** (`#[cfg(test)]`), **integration tests** (`tests/*.rs`), and **doc tests** (`///`).

---

## Prerequisites

- L1 Modules (01–03) and Project 01.

---

## Concept Explanations

### 1. Rust's Module Tree vs. JavaScript ES Modules
In JavaScript/TypeScript, creating `utils.ts` automatically makes it importable from anywhere.
In Rust:
- **A file is ignored by the compiler unless it is declared with `mod`** in its parent module (`src/lib.rs` or `src/main.rs`).
- **Everything is private by default**—even structs and their fields! You must opt in with `pub` (public to everyone) or `pub(crate)` (public only within this crate).
- **Binary + Library Pattern:** Put your core logic in `src/lib.rs` and keep `src/main.rs` thin (`use my_crate::run;`). Why? Because **integration tests in `tests/` can only import `src/lib.rs`**, not `src/main.rs`.

### 2. Three Tiers of Testing Built Into Cargo
1. **Unit tests (`#[cfg(test)] mod tests`):** Live in the same file as the code. `#[cfg(test)]` ensures test code is **not compiled** into release binaries. Unit tests can test private helper functions.
2. **Integration tests (`tests/*.rs`):** Compiled as separate external crates. They can *only* call `pub` items from `src/lib.rs`, verifying your public API contract.
3. **Doc tests (`///`):** Markdown code blocks inside doc comments are compiled and executed by `cargo test`, guaranteeing documentation examples never rot!

### 3. Common Compiler Errors & How to Fix Them

#### Error `E0603`: Module or struct field is private
```text
error[E0603]: function `helper` is private
```
**Fix:** Add `pub` (or `pub(crate)` for internal-only sharing) to the item—and remember that if a `struct` is `pub`, its fields are *still* private unless marked `pub` individually.

---

## Code Examples

### Example 1: Encapsulation & `pub(crate)`
```rust
mod auth {
    pub struct Session {
        pub user_id: u64,
        token_hash: String, // private: callers cannot forge or inspect it directly
    }

    impl Session {
        pub fn new(user_id: u64, raw_token: &str) -> Self {
            Self {
                user_id,
                token_hash: hash(raw_token),
            }
        }
    }

    fn hash(s: &str) -> String {
        format!("hashed:{s}")
    }
}
```

---

## Runnable Exercises

```bash
cd modules/04-modules-crates-and-testing/lab-01-modular-crate
cargo test
cargo run
```

**Expected Output (`cargo run`):**
```text
Hello, Rustacean!
```

Complete [Lab 01: Modular Library Crate with Full Test Suite](lab-01-modular-crate/README.md).

---

## Independent Assignments

1. Create a `src/math.rs` submodule (`pub mod math;` in `src/lib.rs`) with `pub fn clamp(val: i32, min: i32, max: i32) -> i32`.
2. Add unit tests, a doc test, and an integration test for `clamp`.

## Challenge Problems

- Add a `pub(crate) fn internal_check()` and prove that unit tests can call it while `tests/integration_test.rs` cannot.
- Write a `#[should_panic(expected = "min must be <= max")]` test for `clamp` when `min > max`.

## Acceptance Criteria

- `cargo test` passes unit, integration, and doc tests.
- `cargo clippy` passes with zero warnings.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. Why can unit tests access private functions while integration tests in `tests/` cannot?
2. What does `#[cfg(test)]` do?
3. Why is the `src/lib.rs` + thin `src/main.rs` split considered an industry best practice in Rust?

### 2. Code-Reading Exercise
In `lab-01-modular-crate/src/main.rs`, why do we write `use lab_01_modular_crate::greet;` instead of `mod lib; use lib::greet;`?

### 3. Debugging Exercise
A learner creates `src/parser.rs` and writes `use crate::parser::parse;` in `src/lib.rs`, but gets `unresolved import crate::parser`. What single line is missing in `src/lib.rs`?

### 4. Implementation Task
Add `pub fn slugify(input: &str) -> String` (lowercases and replaces spaces with `-`) to `lab-01-modular-crate` with a doc test and an integration test.

### 5. Final Practical Assessment
Complete all tasks in [Lab 01](lab-01-modular-crate/README.md) with `cargo test` passing all 3 test tiers.

---

## Official Documentation References

- [The Rust Book — Ch. 7: Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [The Rust Book — Ch. 11: Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
