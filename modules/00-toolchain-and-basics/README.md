# Module 00: Toolchain, Cargo, and Rust Basics (L0: Beginner)

## Overview

Welcome to Rust! In this module, you will build a solid mental model for the Rust toolchain (`rustc`, `cargo`, `rustfmt`, `clippy`) and master the core building blocks of the language: variables, mutability, shadowing, scalar and compound types, functions, and control flow.

Coming from JavaScript/TypeScript, Rust will feel stricter up front—because **Rust catches type, null, and mutability bugs at compile time rather than in production**.

---

## Learning Objectives

By the end of this module, you will be able to:
- Scaffold, build, run, test, format, and lint Rust projects using `cargo`.
- Explain the difference between `let`, `let mut`, `const`, and variable shadowing (contrasted with JS `const`/`let`).
- Choose appropriate scalar types (`i32`, `u64`, `usize`, `f64`, `bool`, `char`) and compound types (tuples, arrays).
- Write typed functions and distinguish **statements** from **expressions**.
- Control program flow with `if`/`else` expressions, `loop`, `while`, and `for`.
- Read and resolve common beginner compiler errors (`E0384`, `E0308`, `E0277`).

---

## Prerequisites

- General software engineering experience (JavaScript/TypeScript, Python, or similar).
- Rust toolchain installed (`rustc --version` and `cargo --version`).

---

## Concept Explanations

### 1. Cargo vs. npm / Node.js Tooling

| JavaScript / TypeScript | Rust Equivalent | Purpose |
| :--- | :--- | :--- |
| `package.json` | `Cargo.toml` | Project metadata & dependencies |
| `package-lock.json` | `Cargo.lock` | Deterministic dependency versions |
| `node_modules/` | `target/` | Compiled artifacts & cached builds |
| `npm run build` / `tsc` | `cargo build` / `cargo check` | Compile (or fast type-check with `check`) |
| `node index.js` | `cargo run` | Compile and execute binary |
| `jest` / `vitest` | `cargo test` | Run unit, integration, and doc tests |
| `eslint` | `cargo clippy` | Idiomatic Rust linter |
| `prettier` | `cargo fmt` | Official code formatter |

> **Tip:** Use `cargo check` during rapid coding—it verifies types and ownership without generating machine code, making it much faster than `cargo build`.

---

### 2. Variables: Immutability by Default, `mut`, `const`, and Shadowing

In JavaScript:
- `let x = 5` is mutable.
- `const x = 5` cannot be reassigned, *though objects/arrays inside `const` can still be mutated*.

In Rust:
- **`let x = 5;` is immutable by default.** Neither `x` nor its contents can be changed.
- **`let mut x = 5;`** explicitly opts into mutability. This signals to every reader (and the compiler) that `x` will change.
- **`const MAX_USERS: u32 = 100;`** is a compile-time constant. It *must* have an explicit type annotation and a value known at compile time.
- **Shadowing (`let x = ...; let x = ...;`)** creates a *brand-new variable* with the same name in the same scope, allowing you to transform a value or even change its type without inventing `x_str`, `x_num` names:
```rust
let port = "8080";           // &str
let port: u16 = 8080;        // shadows `port` with a u16
```

---

### 3. Scalar & Compound Types (No Implicit Coercion!)

JavaScript silently coerces types (`"5" + 1 === "51"`, `5 / 2 === 2.5`). Rust **never** implicitly coerces numeric types:
- **Signed integers:** `i8`, `i16`, `i32` (default), `i64`, `i128`, `isize`
- **Unsigned integers:** `u8`, `u16`, `u32`, `u64`, `u128`, `usize` (used for array/slice indexing and lengths)
- **Floats:** `f32`, `f64` (default). Note: integer division `9 / 5` equals `1`, whereas `9.0 / 5.0` equals `1.8`.
- **Boolean:** `bool` (`true` / `false`)
- **Character:** `char` (4-byte Unicode scalar value, single quotes `'🦀'`)
- **Tuple:** Fixed-length heterogeneous group: `let pair: (i32, f64) = (10, 3.14);` (accessed via `pair.0`, `pair.1` or destructured `let (a, b) = pair;`)
- **Array:** Fixed-length homogeneous stack-allocated list: `let nums: [i32; 3] = [1, 2, 3];`

---

### 4. Statements vs. Expressions

This is one of the most important syntax rules in Rust:
- **Statement:** Performs an action and returns nothing (`()`). Ends with a semicolon `;`.
  ```rust
  let x = 5; // statement
  ```
- **Expression:** Evaluates to a value. Does **not** end with `;`.
  ```rust
  fn add(a: i32, b: i32) -> i32 {
      a + b // expression: this is the return value!
  }
  ```
Because `if` and `{ ... }` blocks are expressions, you can assign their result directly:
```rust
let status = if is_ready { "ready" } else { "waiting" };
```

---

### 5. Common Compiler Errors & How to Fix Them

#### Error `E0384`: Cannot assign twice to immutable variable
```text
error[E0384]: cannot assign twice to immutable variable `count`
 --> src/main.rs:3:5
  |
2 |     let count = 0;
  |         ----- first assignment to `count`
3 |     count = 1;
  |     ^^^^^^^^^ cannot assign twice to immutable variable
```
**Fix:** Add `mut` (`let mut count = 0;`) or shadow it if you only need a one-time transformation (`let count = count + 1;`).

#### Error `E0308`: Mismatched types (often caused by a trailing semicolon!)
```text
error[E0308]: mismatched types
 --> src/main.rs:1:25
  |
1 | fn double(x: i32) -> i32 {
  |    ------            ^^^ expected `i32`, found `()`
2 |     x * 2;
  |          - help: remove this semicolon to return this value
```
**Fix:** Remove the `;` on `x * 2` so it is an expression returning `i32` instead of a statement returning `()` (unit).

---

## Code Examples

### Example 1: Expressions, Tuples, and Loops
```rust
fn main() {
    let base = 10;
    let doubled = {
        let offset = 2;
        (base + offset) * 2
    };
    println!("Doubled: {doubled}");

    // `loop` can return a value via `break`
    let mut attempts = 0;
    let result = loop {
        attempts += 1;
        if attempts == 3 {
            break attempts * 10;
        }
    };
    println!("Result after {attempts} attempts: {result}");

    // `for` over a range (1..=3 includes 3)
    for n in 1..=3 {
        println!("Step {n}");
    }
}
```
**Expected Output:**
```text
Doubled: 24
Result after 3 attempts: 30
Step 1
Step 2
Step 3
```

---

## Runnable Exercises

Navigate to the lab and run it:
```bash
cd modules/00-toolchain-and-basics/lab-01-unit-converter
cargo run
cargo test
```

**Expected Output (`cargo run`):**
```text
=== Rust Unit Converter ===
100°C = 212.00°F
32°F = 0.00°C
5 km = 3.11 miles
```

Complete all guided, independent, and challenge tasks in [Lab 01: CLI Temperature & Unit Converter](lab-01-unit-converter/README.md).

---

## Independent Assignments

1. **BMI Calculator:** Write `calculate_bmi(weight_kg: f64, height_m: f64) -> f64` and `bmi_category(bmi: f64) -> &'static str` (`"Underweight"`, `"Normal"`, `"Overweight"`, `"Obese"`). Write unit tests for each boundary.
2. **FizzBuzz:** Print FizzBuzz for `1..=30` using a `for` loop and `if`/`else if`/`else`.

## Challenge Problems

- **Compound Interest Loop:** Write `compound_interest(principal: f64, annual_rate: f64, years: u32) -> f64` using a `loop` that breaks with the final balance once `year == years`.

## Acceptance Criteria

- `cargo fmt --check` passes with zero diffs.
- `cargo clippy` produces zero warnings.
- `cargo test` passes all unit tests.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. Why does Rust make variables immutable by default, unlike JavaScript `let`?
2. What is the difference between `let mut x = 5; x = 6;` and `let x = 5; let x = 6;`?
3. Why does `9 / 5` evaluate to `1` in Rust, and how do you get `1.8`?

### 2. Code-Reading Exercise
What does this code print, and what is the type of `label`?
```rust
let score = 85;
let label = if score >= 90 {
    "A"
} else if score >= 80 {
    "B"
} else {
    "C"
};
println!("{label}");
```

### 3. Debugging Exercise
Identify and fix both errors in this snippet without running it first:
```rust
fn multiply(a: i32, b: f64) -> f64 {
    a * b;
}
```

### 4. Implementation Task
Write a function `is_leap_year(year: u32) -> bool` (divisible by 4, except centuries unless divisible by 400) and test `2000`, `1900`, `2024`, and `2023`.

### 5. Final Practical Assessment
Complete all tasks and tests in [Lab 01](lab-01-unit-converter/README.md) with `cargo test` and `cargo clippy` passing cleanly.

---

## Official Documentation References

- [The Rust Book — Ch. 1: Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
- [The Rust Book — Ch. 3: Common Programming Concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
