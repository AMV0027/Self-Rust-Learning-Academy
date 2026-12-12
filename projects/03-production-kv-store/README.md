# Project 03: Production Concurrent Key-Value Store (L3: Advanced Capstone)

## Problem Statement
Build a thread-safe, persistent Key-Value Store (`kvstore`) with a TCP server interface supporting `SET <key> <value>`, `GET <key>`, `DEL <key>`, and `STATS`.

## Requirements
1. Concurrent client handling using a thread pool or `tokio` (if adding dependencies).
2. Thread-safe in-memory storage (`Arc<RwLock<HashMap<String, String>>>`).
3. Append-only write-ahead log (WAL) for persistence across restarts.
4. Graceful shutdown and structured error responses (`ERR <message>`).

## Technical Constraints
- Zero `unsafe` code.
- All commands and WAL recovery must be covered by unit and integration tests.

## Suggested Architecture
- `KvStore` in `src/lib.rs` wrapping `Arc<RwLock<HashMap<String, String>>>` + WAL file handle.
- `Command` enum (`Set(String, String)`, `Get(String)`, `Del(String)`, `Stats`) with `Command::parse(line: &str) -> Result<Command, String>`.
- `src/main.rs` binding `TcpListener` and dispatching connections.

## Milestones
1. **Milestone 1:** Implement `Command::parse` and `KvStore` in-memory operations with unit tests.
2. **Milestone 2:** Add `RwLock` concurrency tests (multiple reader/writer threads).
3. **Milestone 3:** Add append-only WAL persistence and startup replay.
4. **Milestone 4:** Wire up TCP server loop.

## Test Cases
- `SET foo bar` followed by `GET foo` returns `bar`.
- `DEL foo` removes the key; subsequent `GET foo` returns `NULL`.
- Restarting `KvStore` from the WAL file restores previous keys.

## Completion Criteria
- `cargo test` passes all unit, concurrency, and persistence tests.
- `cargo clippy` passes with zero warnings.
