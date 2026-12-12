# Project 01: CLI Todo Manager (L1: Foundational)

## Problem Statement
Build a command-line Todo & Task Manager in Rust that persists tasks to a local file (`todos.txt`) without external dependencies.

## Requirements
1. **Add a task:** `cargo run -- add "Learn Rust ownership"`
2. **List tasks:** `cargo run -- list` (displays ID, status `[ ]` or `[x]`, and title)
3. **Complete a task:** `cargo run -- done 1`
4. **Delete a task:** `cargo run -- remove 1`
5. **Persistence:** Tasks are saved to and loaded from `todos.txt` using `std::fs`.

## Technical Constraints
- Use only the Rust standard library (`std`).
- No `.unwrap()` on user input or file I/O; return `Result<(), String>` or a custom error enum.
- Separate parsing/storage logic from `main()` so it can be unit-tested.

## Suggested Architecture
- `Task` struct (`id: usize`, `title: String`, `done: bool`)
- `TodoList` struct wrapping `Vec<Task>` with `add`, `complete`, `remove`, `serialize`, and `deserialize` methods
- `Command` enum (`Add(String)`, `List`, `Done(usize)`, `Remove(usize)`) parsed from `std::env::args()`

## Milestones
1. **Milestone 1:** Define `Task` and `TodoList` in memory with unit tests.
2. **Milestone 2:** Implement `serialize` and `deserialize` (e.g., `1|false|Buy milk`) with unit tests.
3. **Milestone 3:** Wire up `std::fs::read_to_string` and `std::fs::write`.
4. **Milestone 4:** Parse CLI arguments into `Command` and execute.

## Test Cases
- Adding a task assigns an incremental ID and defaults `done = false`.
- Completing a non-existent ID returns `Err(...)`.
- Serializing and deserializing a `TodoList` preserves all tasks.

## Completion Criteria
- All 4 CLI commands work end-to-end.
- `cargo test` passes at least 4 unit tests.
- `cargo clippy` passes with zero warnings.
