# Project 02: Mini Grep CLI (L2: Intermediate)

## Problem Statement
Build a fast, modular CLI text search tool (`minigrep`) that searches a file for a query string, supporting case-insensitive mode and line-number output.

## Requirements
1. Usage: `cargo run -- <query> <file_path> [--ignore-case]`
2. Print matching lines with 1-based line numbers (`12: matching line`).
3. Return clear errors to `stderr` (`eprintln!`) and exit with non-zero status on invalid arguments or missing files.

## Technical Constraints
- Split into `src/lib.rs` (logic) and `src/main.rs` (CLI entrypoint).
- Use iterators (`lines().enumerate().filter(...)`) rather than manual index loops.
- Zero external dependencies.

## Suggested Architecture
- `Config` struct (`query: String`, `file_path: String`, `ignore_case: bool`) with `Config::build(args: &[String]) -> Result<Config, &'static str>`
- `search<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)>`
- `search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)>`

## Milestones
1. **Milestone 1:** Implement `Config::build` and unit tests.
2. **Milestone 2:** Implement `search` and `search_case_insensitive` with unit tests.
3. **Milestone 3:** Wire up file reading in `run(config: Config) -> Result<(), Box<dyn std::error::Error>>`.

## Test Cases
- Case-sensitive search returns only exact-case matches.
- Case-insensitive search matches regardless of casing.
- Missing CLI arguments return `Err(...)`.

## Completion Criteria
- `cargo test` passes all unit and integration tests.
- `cargo clippy` passes with zero warnings.
