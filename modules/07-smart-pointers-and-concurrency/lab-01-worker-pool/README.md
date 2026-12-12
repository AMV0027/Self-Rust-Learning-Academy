# Lab 01: Multi-Threaded Worker Pool

- **Difficulty Level:** L3 (Advanced)
- **Estimated Completion Time:** 60 minutes

## Learning Objectives
- Spawn multiple OS threads with `std::thread::spawn` and join them.
- Share mutable state safely using `Arc<Mutex<T>>`.
- Understand `MutexGuard` drop timing and avoiding `E0597`.

## Prerequisites
- [Module 07 README](README.md)

## Concept Explanation
`Arc::clone(&completed)` increments an atomic reference count and gives each thread its own handle to the same `Mutex<usize>`. The `move` keyword transfers `completed_ref` and `id` into the thread's closure.

## Practical Examples
Inspect `src/main.rs`:
- `Arc::clone(&completed)`: preferred over `completed.clone()` by Rust convention because it makes cheap pointer-count increments visually distinct from deep data clones.
- `completed_ref.lock().expect("mutex poisoned")`: acquires the mutex and returns a `MutexGuard<usize>`.
- `let total = *completed.lock().expect("mutex poisoned"); total`: extracts the `usize` into `total` so the temporary `MutexGuard` is dropped *before* `completed` goes out of scope at the end of `run_jobs`.

## Guided Exercises
1. Run `cargo run` several times and notice that the `"Worker processed job ..."` lines may print in different orders, while `"Final completed count: 4"` is always deterministic.
2. Run `cargo test`.

## Independent Tasks
1. Refactor `run_jobs` (or add a new function `run_jobs_via_channel`) to use `std::sync::mpsc::channel` so each worker sends its `id` back to the main thread instead of locking a shared counter.
2. Add a unit test verifying all job IDs are received.

## Challenge Exercises
- Modify `run_jobs` to return `Result<usize, String>` instead of calling `.expect(...)` on `join()`, handling a panicking worker thread gracefully.

## Expected Behavior
```text
Worker processed job 1
Worker processed job 2
Worker processed job 3
Worker processed job 4
Final completed count: 4
```

## Acceptance Criteria
- `cargo test` passes all tests.
- `cargo clippy` passes with zero warnings.

## Common Mistakes
- Returning `*completed.lock().unwrap()` directly at the end of a block (`E0597` borrow-too-short error).
- Holding a `MutexGuard` across a slow operation or another `.lock()` call, risking contention or deadlocks.

## Knowledge Check
- When is a `MutexGuard` automatically unlocked in Rust?

## Further Reading
- [Shared-State Concurrency — The Rust Book](https://doc.rust-lang.org/book/ch16-03-shared-state.html)
