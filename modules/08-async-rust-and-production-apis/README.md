# Module 08: Async Rust and Production APIs (L3: Advanced)

## Overview

In JavaScript/Node.js, `async`/`await` is built into the V8 runtime and Promises start executing immediately. In Rust, `async`/`await` compiles into **zero-cost state machines** implementing the `std::future::Future` trait, and you choose an async runtime (most commonly **Tokio**) to drive them.

This module bridges the gap between how `Future`s work under the hood and how production Rust web services are built (`tokio` + `axum` + `serde` + `tracing`).

---

## Learning Objectives

By the end of this module, you will be able to:
- Explain why Rust `Future`s are **lazy** (unlike JavaScript `Promise`s, which are eager).
- Read and write `async fn` and `.await` expressions and understand `Poll::Ready` vs `Poll::Pending`.
- Avoid blocking the async executor (never call `std::thread::sleep` or hold `std::sync::Mutex` across `.await`).
- Build and test an HTTP/1.1 router (`/health`, `/echo`, `404`) and understand how `tokio` + `axum` scale it in production.

---

## Prerequisites

- [Module 07: Smart Pointers and Concurrency](../07-smart-pointers-and-concurrency/README.md)

---

## Concept Explanations

### 1. Rust `Future` vs. JavaScript `Promise`

| Aspect | JavaScript `Promise` | Rust `Future` |
| :--- | :--- | :--- |
| **Execution** | **Eager** (starts as soon as created) | **Lazy** (does nothing until `.await`ed or polled) |
| **Runtime** | Built into JS engine (V8/libuv) | Pluggable (`tokio`, `smol`, or custom executor) |
| **Cancellation** | Needs `AbortController` | Dropping a `Future` cancels it automatically! |
| **Memory** | Heap-allocated Promise objects | Compiled into a stack/state-machine `enum` |

### 2. How `Future::poll` Works
Every `async fn` desugars into a function returning `impl Future<Output = T>`:
```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```
An executor (like `tokio::main`) calls `poll()`. If the I/O isn't ready, `poll()` returns `Poll::Pending` and registers a `Waker` so the OS notifies the executor when data arrives.

### 3. The Golden Rule of Async Rust: Never Block the Executor
In Node.js, a synchronous `fs.readFileSync` blocks the single event loop.
In Tokio, a small pool of worker threads (usually 1 per CPU core) runs thousands of async tasks. Calling `std::thread::sleep` or CPU-heavy loops inside an `async fn` starves other tasks.
- **For async I/O / timers:** use `tokio::time::sleep`, `tokio::fs`, `tokio::net`.
- **For CPU-heavy work:** use `tokio::task::spawn_blocking`.

### 4. Production Rust Web Stack
When building production APIs on crates.io, the industry-standard stack is:
- **`tokio`:** Multi-threaded async runtime (`#[tokio::main]`).
- **`axum`:** Ergonomic HTTP router built on `tower` middleware (`Router::new().route("/health", get(health_handler))`).
- **`serde` + `serde_json`:** Zero-boilerplate JSON serialization (`#[derive(Serialize, Deserialize)]`).
- **`tracing` + `tracing-subscriber`:** Structured, async-aware logging and OpenTelemetry spans.

### 5. Common Compiler Errors & How to Fix Them

#### Warning/Bug: Unused `Future` that must be used
```text
warning: unused implementer of `Future` that must be used
  --> src/main.rs:10:5
   |
10 |     process_request();
   |     ^^^^^^^^^^^^^^^^^
   = note: futures do nothing unless you `.await` or poll them
```
**Fix:** Add `.await` (`process_request().await;`).

#### Error: `std::sync::MutexGuard` held across `.await` (`!Send`)
If you lock a `std::sync::Mutex` and then `.await` before dropping the guard, the task cannot move between Tokio worker threads.
**Fix:** Scope the lock in `{ let mut data = state.lock().unwrap(); ... }` *before* `.await`, or use `tokio::sync::Mutex` if you must lock across `.await`.

---

## Code Examples

### Example 1: Zero-Dependency `async fn` & Minimal Executor
In [Lab 01](lab-01-http-health-service/src/main.rs), `block_on` polls a `Future` to completion using `std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker}`—proving that `async`/`await` is built directly into Rust's core language!

---

## Runnable Exercises

```bash
cd modules/08-async-rust-and-production-apis/lab-01-http-health-service
cargo test
cargo run
```

Then visit `http://127.0.0.1:7878/health` in your browser or run `curl http://127.0.0.1:7878/health`.

**Expected Output (`curl`):**
```json
{"status":"ok"}
```

Complete [Lab 01: Async Future & HTTP Health Service](lab-01-http-health-service/README.md).

---

## Independent Assignments

1. Add a `/version` route returning `200 OK` with `{"version":"0.1.0"}` and unit-test it.
2. Add an `async fn compute_health_report() -> String` that `.await`s two helper `async fn`s and run it via `block_on` in a test.

## Challenge Problems

- Add request counting with `Arc<AtomicUsize>` (`Ordering::Relaxed`) and expose `GET /metrics` returning `{"requests": N}`.
- Handle incoming TCP connections concurrently using `std::thread::spawn`.

## Acceptance Criteria

- `cargo test` passes both async `Future` tests and HTTP router tests.
- `cargo clippy` passes with zero warnings.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. Why does calling an `async fn` without `.await` do nothing in Rust, unlike calling an `async function` in JavaScript?
2. Why should you never call `std::thread::sleep` inside a Tokio `async fn`?
3. How does dropping a `Future` in Rust relate to request cancellation?

### 2. Code-Reading Exercise
In `lab-01-http-health-service/src/main.rs`, what does `Pin::new_unchecked(&mut future)` guarantee, and why does `Future::poll` require `Pin`?

### 3. Debugging Exercise
Why does this fail to compile in a multi-threaded Tokio task?
```rust
async fn handler(state: Arc<std::sync::Mutex<Vec<String>>>) {
    let mut guard = state.lock().unwrap();
    guard.push("item".to_string());
    some_async_io().await;
}
```

### 4. Implementation Task
Write an `async fn fetch_pair() -> (i32, i32)` that awaits two `async fn` values and returns their tuple, verified with `block_on` in `#[test]`.

### 5. Final Practical Assessment
Complete all tasks in [Lab 01](lab-01-http-health-service/README.md) and **Project 03: Production KV Store** (`projects/03-production-kv-store/README.md`).

---

## Official Documentation References

- [Asynchronous Programming in Rust (The Async Book)](https://rust-lang.github.io/async-book/)
- [The Rust Book — Ch. 20: Building a Multithreaded Web Server](https://doc.rust-lang.org/book/ch20-00-final-project-a-web-server.html)
- [`std::future::Future` Documentation](https://doc.rust-lang.org/std/future/trait.Future.html)
