# Lab 01: CLI Temperature & Unit Converter

- **Difficulty Level:** L0 (Beginner)
- **Estimated Completion Time:** 45 minutes

## Learning Objectives
- Build, run, and test a standalone crate with `cargo run` and `cargo test`.
- Write functions with explicit `f64` parameters and return values.
- Use `format!` / `println!` precision specifiers (`{:.2}`) and floating-point assertions in tests.

## Prerequisites
- [Module 00 README](README.md)

## Concept Explanation
Unlike JavaScript's single `number` type (IEEE-754 double), Rust separates integers (`i32`, `u32`) from floats (`f32`, `f64`). In arithmetic, both operands must share the exact same type—so `9.0 / 5.0` is `f64`, whereas `9 / 5` is integer division (`1`).

## Practical Examples
Inspect `src/main.rs`:
- `celsius_to_fahrenheit(c: f64) -> f64` returns `c * (9.0 / 5.0) + 32.0` without a trailing semicolon (expression return).
- In `#[cfg(test)] mod tests`, floating-point equality is checked with `(actual - expected).abs() < 1e-6` rather than `==`, because IEEE-754 floating-point arithmetic can introduce tiny rounding differences.
- `println!("{c}°C = {:.2}°F", ...)` uses inline variable interpolation (`{c}`) and a positional format specifier (`{:.2}` for 2 decimal places).

## Guided Exercises
1. Run `cargo run` in this directory and verify the output matches the Expected Behavior below.
2. Run `cargo test` and observe how Cargo compiles and executes the `tests` module.
3. Run `cargo clippy` and `cargo fmt --check`.

## Independent Tasks
1. Add a unit test `test_km_to_miles` in `src/main.rs` verifying `km_to_miles(5.0)` is approximately `3.106855`.
2. Implement `miles_to_km(miles: f64) -> f64` (`miles / 0.621371`) and write a unit test for it.

## Challenge Exercises
- Implement `print_celsius_table(start: i32, end: i32)` using a `for c in start..=end` loop, converting `c as f64` to call `celsius_to_fahrenheit` and printing a clean aligned table.

## Expected Behavior
```text
=== Rust Unit Converter ===
100°C = 212.00°F
32°F = 0.00°C
5 km = 3.11 miles
```

## Acceptance Criteria
- `cargo test` passes all existing and newly added tests.
- `cargo clippy` reports zero warnings.
- `cargo fmt --check` passes.

## Common Mistakes
- Writing `9 / 5` instead of `9.0 / 5.0` (evaluates to `1`, breaking temperature math).
- Adding a semicolon `;` to the final line of a function returning `f64`.
- Using `assert_eq!` on `f64` values instead of an epsilon comparison (`(a - b).abs() < 1e-6`).

## Knowledge Check
- Why do we use `(actual - expected).abs() < 1e-6` in floating-point unit tests instead of `assert_eq!(actual, expected)`?

## Further Reading
- [Data Types — The Rust Book](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [How Functions Work — The Rust Book](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
