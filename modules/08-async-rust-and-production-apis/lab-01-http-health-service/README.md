# Lab 01: Async Future & HTTP Health Service

- **Difficulty Level:** L3 (Advanced)
- **Estimated Completion Time:** 60 minutes

## Learning Objectives
- Run real `async fn` / `.await` code using `std::future::Future` and a minimal `block_on` executor.
- Parse HTTP/1.1 request lines and route `/health` and `404` responses.
- Format valid HTTP/1.1 responses with `Content-Type` and `Content-Length` headers.

## Prerequisites
- [Module 08 README](README.md)

## Concept Explanation
Before adding heavy frameworks like `tokio` and `axum`, seeing how `async fn` compiles to a `Future` polled by `block_on` demystifies Rust's async model completely.

## Practical Examples
Inspect `src/main.rs`:
- `async_health_check()` is an `async fn` that `.await`s `async_service_name()`—demonstrating lazy `Future` composition.
- `block_on<F: Future>(mut future: F) -> F::Output` creates a no-op `Waker` and polls the `Future` in a loop until `Poll::Ready(val)` is returned.
- `route_request(request_line: &str)` is a pure function returning `(&'static str, String)`, making HTTP routing trivial to unit-test without opening network sockets.
- `handle_connection` reads the first line via `BufReader` and writes a formatted HTTP/1.1 response with `\r\n\r\n` separating headers from body.

## Guided Exercises
1. Run `cargo test` to verify both the `async`/`await` tests and HTTP router tests pass.
2. Run `cargo run` and open `http://127.0.0.1:7878/health` in your browser (or `curl http://127.0.0.1:7878/health`).

## Independent Tasks
1. Add a `/version` route returning `200 OK` and `{"version":"0.1.0"}`.
2. Add a unit test `test_version_route` for `/version`.

## Challenge Exercises
- Add a shared `Arc<AtomicUsize>` request counter and expose `GET /metrics` returning `{"requests": <count>}`.
- Dispatch `handle_connection` onto `std::thread::spawn` so slow clients don't block other requests.

## Expected Behavior
- `cargo test` passes all async and HTTP router tests.
- `GET /health` returns `200 OK` with `{"status":"ok","service":"rust-academy"}`.

## Acceptance Criteria
- `cargo test` passes all tests.
- `cargo clippy` passes with zero warnings.

## Common Mistakes
- Using `\n\n` instead of `\r\n\r\n` between HTTP headers and the response body.
- Forgetting `Content-Length` in HTTP/1.1 responses (causing `curl` or browsers to hang waiting for EOF).

## Knowledge Check
- What is the difference between `block_on` (polling one `Future` on the current thread) and `tokio::spawn` (scheduling concurrent tasks across a thread pool)?

## Further Reading
- [Building a Single-Threaded Web Server — The Rust Book](https://doc.rust-lang.org/book/ch20-01-single-threaded.html)
- [Under the Hood: Executing `Future`s and Tasks](https://rust-lang.github.io/async-book/02_execution/01_chapter.html)
