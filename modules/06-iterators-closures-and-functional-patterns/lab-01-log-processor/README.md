# Lab 01: Log Stream Processor

- **Difficulty Level:** L2 (Intermediate)
- **Estimated Completion Time:** 45 minutes

## Learning Objectives
- Process multi-line text with lazy iterators (`lines`, `filter_map`, `collect`).
- Return borrowed `&str` slices from input logs with zero string allocations.

## Prerequisites
- [Module 06 README](README.md)

## Concept Explanation
`filter_map` combines `.filter()` and `.map()` in a single pass: any closure returning `Some(val)` keeps `val`, and `None` discards the item.

## Practical Examples
Inspect `src/main.rs`:
- `logs.lines()` yields `&str` slices for each line (handling both `\n` and `\r\n` cross-platform!).
- `line.trim().strip_prefix("ERROR: ")` returns `Some(rest)` if the line starts with `"ERROR: "`, or `None` otherwise—making it a perfect fit for `.filter_map(...)`.
- `.collect()` gathers the resulting `&str` slices into a `Vec<&str>`, inferred from the function's return type.

## Guided Exercises
1. Run `cargo run` and `cargo test`.
2. Notice how `extract_errors` allocates only a single `Vec<&str>` of pointers—no `String` copies are made!

## Independent Tasks
1. Implement `count_by_level(logs: &str, level: &str) -> usize` (e.g., `level = "WARN"` counts lines starting with `"WARN:"`).
2. Add a unit test `test_count_by_level` covering `"INFO"`, `"WARN"`, and `"ERROR"`.

## Challenge Exercises
- Implement `summarize_levels(logs: &str) -> std::collections::HashMap<&str, usize>` using `.filter_map(|line| line.trim().split_once(':'))` and `.fold(...)`.

## Expected Behavior
```text
Error count: 2
Errors: ["DB connection failed", "Timeout on /api/users"]
```

## Acceptance Criteria
- `cargo test` passes all existing and newly added tests.
- `cargo clippy` passes with zero warnings.

## Common Mistakes
- Forgetting to call a consumer like `.collect()` on a lazy iterator chain.
- Calling `.to_string()` inside `.map(...)` unnecessarily when `&str` slices suffice.

## Knowledge Check
- Why does `strip_prefix("ERROR: ")` return `Option<&str>` instead of `bool`?

## Further Reading
- [Processing a Series of Items with Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
