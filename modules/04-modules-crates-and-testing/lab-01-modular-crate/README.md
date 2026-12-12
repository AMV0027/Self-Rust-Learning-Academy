# Lab 01: Modular Library Crate with Full Test Suite

- **Difficulty Level:** L2 (Intermediate)
- **Estimated Completion Time:** 45 minutes

## Learning Objectives
- Separate a crate into `src/lib.rs`, `src/main.rs`, and `tests/integration_test.rs`.
- Write and run unit tests, integration tests, and doc tests via `cargo test`.

## Prerequisites
- [Module 04 README](README.md)

## Concept Explanation
Cargo treats `src/lib.rs` as the library root (named after `package.name` with hyphens converted to underscores: `lab_01_modular_crate`). Both `src/main.rs` and `tests/*.rs` import from it as an external consumer.

## Practical Examples
Inspect `src/lib.rs`, `src/main.rs`, and `tests/integration_test.rs`:
- `///` doc comments in `src/lib.rs` contain a ``` code block—`cargo test` extracts and runs it as a **doc test**.
- `#[cfg(test)] mod tests` in `src/lib.rs` contains **unit tests** (`use super::*;` imports items from the parent module).
- `tests/integration_test.rs` imports `lab_01_modular_crate::greet` as a **black-box integration test**.

## Guided Exercises
1. Run `cargo test` and observe the three separate test runner sections in the output (unit tests, integration tests, doc-tests).
2. Run `cargo doc --open` (or `cargo doc --no-deps`) to see how `///` comments generate HTML documentation.

## Independent Tasks
1. Create `src/text.rs`, declare `pub mod text;` in `src/lib.rs`, and implement `pub fn slugify(input: &str) -> String`.
2. Add a doc test on `slugify` and an integration test in `tests/integration_test.rs`.

## Challenge Exercises
- Add a `src/text/normalize.rs` nested submodule and re-export a function at `text::` level using `pub use normalize::...;`.

## Expected Behavior
`cargo test` runs unit tests, integration tests, and doc tests, and all pass.

## Acceptance Criteria
- `cargo test` passes all 3 test tiers.
- `cargo clippy` passes with zero warnings.

## Common Mistakes
- Using hyphens instead of underscores when importing the crate (`lab-01-modular-crate` in `Cargo.toml` becomes `lab_01_modular_crate` in Rust code).
- Forgetting `pub mod ...;` in `src/lib.rs` when adding a new `.rs` file.

## Knowledge Check
- Why does `Cargo.toml` name `lab-01-modular-crate` become `lab_01_modular_crate` in `use` statements?

## Further Reading
- [Test Organization — The Rust Book](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
