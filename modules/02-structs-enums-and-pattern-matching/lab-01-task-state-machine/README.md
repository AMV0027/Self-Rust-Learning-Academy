# Lab 01: Task & Status State Machine

- **Difficulty Level:** L1 (Foundational)
- **Estimated Completion Time:** 45 minutes

## Learning Objectives
- Model domain state transitions with `struct` and `enum`.
- Use `match` for exhaustive state formatting and validation.
- Derive `Debug` and `PartialEq` for assertions in unit tests.

## Prerequisites
- [Module 02 README](README.md)

## Concept Explanation
Encoding states in an `enum` makes invalid states unrepresentable: a `Pending` task cannot accidentally have a stale percentage, and an `InProgress(u8)` task *always* carries its progress percentage.

## Practical Examples
Inspect `src/main.rs`:
- `#[derive(Debug, PartialEq)]` auto-generates formatting (`{:?}`) and equality (`==`) for `TaskStatus`, which `assert_eq!` requires in tests.
- `Task::new(id: u32, title: &str) -> Self` uses `Self` as a shorthand for `Task` inside `impl Task`.
- `match &self.status` borrows `self.status` so `String` payloads inside variants aren't moved out of `self`.

## Guided Exercises
1. Run `cargo run` and `cargo test`.
2. Inspect `Task::summary` in `src/main.rs` and trace how `InProgress(pct)` destructures the inner `u8`.

## Independent Tasks
1. Add a `Blocked(String)` variant to `TaskStatus` (holding the blocker reason).
2. Handle `TaskStatus::Blocked(reason)` in `Task::summary` (e.g., `format!("Blocked: {reason}")`).
3. Add a unit test verifying `Blocked`.

## Challenge Exercises
- Add a `transition(&mut self, next: TaskStatus) -> Result<(), &'static str>` method that forbids transitioning from `TaskStatus::Completed` back to `Pending` or `InProgress`.

## Expected Behavior
```text
Task #1: Build API -> Pending
Task #1: Build API -> InProgress (50%)
Task #1: Build API -> Completed
```

## Acceptance Criteria
- `cargo test` passes all existing and newly added tests.
- `cargo clippy` passes with zero warnings.

## Common Mistakes
- Matching on `self.status` instead of `&self.status` when a variant contains a non-`Copy` type like `String`, causing a partial move error (`E0507`).
- Forgetting `#[derive(Debug, PartialEq)]` before using `assert_eq!` on an enum.

## Knowledge Check
- Why does `match &self.status` work when a variant holds a `String`, whereas `match self.status` would fail to compile inside `fn summary(&self)`?

## Further Reading
- [The `match` Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)
