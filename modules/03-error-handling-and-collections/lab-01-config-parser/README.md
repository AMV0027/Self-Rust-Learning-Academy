# Lab 01: Resilient Config & CSV Parser

- **Difficulty Level:** L1 (Foundational)
- **Estimated Completion Time:** 60 minutes

## Learning Objectives
- Parse `key=value` configuration text into a `HashMap<String, String>`.
- Propagate custom `ConfigError` values cleanly with `?` and `ok_or_else`.
- Test both success and failure (`unwrap_err()`) paths.

## Prerequisites
- [Module 03 README](README.md)

## Concept Explanation
Combining `split_once('=')` (which returns `Option<(&str, &str)>`) with `.ok_or_else(|| ...)` turns an `Option` into a `Result` without allocating an error `String` unless the error actually happens.

## Practical Examples
Inspect `src/main.rs`:
- `trimmed.split_once('=')`: splits on the *first* `=` only (safe even if the value itself contains `=`).
- `.ok_or_else(|| ConfigError::InvalidFormat(...))?`: lazily constructs the `Err` only when `split_once` returns `None`, then `?` returns it immediately.
- `cfg.get("host").map(String::as_str)`: converts `Option<&String>` to `Option<&str>` for clean `assert_eq!` comparisons in tests.

## Guided Exercises
1. Run `cargo run` and `cargo test`.
2. Trace what happens when `parse_config` encounters `"bad_line"` vs `"=value"`.

## Independent Tasks
1. Ignore comment lines starting with `#` (`if trimmed.is_empty() || trimmed.starts_with('#') { continue; }`).
2. Add a unit test `test_comments_and_blank_lines` verifying comments are skipped.

## Challenge Exercises
- Implement `std::fmt::Display` and `std::error::Error` for `ConfigError` so callers can print `{e}` nicely and compose it with `?`.

## Expected Behavior
```text
Parsed config: {"host": "127.0.0.1", "port": "8080"}
Error on invalid line: InvalidFormat("missing '=' in: bad_line")
```

## Acceptance Criteria
- `cargo test` passes all existing and newly added tests.
- Zero `.unwrap()` calls inside `parse_config`.
- `cargo clippy` passes with zero warnings.

## Common Mistakes
- Using `split('=')` and indexing `[0]`/`[1]` directly, which panics if `=` is missing or breaks if a value contains `=`.
- Using `.ok_or(ConfigError::InvalidFormat(format!(...)))` instead of `.ok_or_else(|| ...)`, which eagerly allocates the `String` even on valid lines.

## Knowledge Check
- Why is `.ok_or_else(|| ...)` preferred over `.ok_or(...)` when constructing an error that allocates a `String`?

## Further Reading
- [Recoverable Errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
