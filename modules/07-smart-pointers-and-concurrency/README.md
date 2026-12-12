# Module 07: Smart Pointers and Concurrency (L3: Advanced)

## Overview

JavaScript executes on a single-threaded event loop (requiring Web Workers or worker threads with serialized message passing). Rust gives you **fearless concurrency**: true multi-core OS threads where **data races are prevented at compile time** by the type system (`Send`, `Sync`, `Arc<T>`, `Mutex<T>`, `RwLock<T>`).

---

## Learning Objectives

By the end of this module, you will be able to:
- Use `Box<T>` for heap allocation, recursive types, and trait objects (`Box<dyn Trait>`).
- Share ownership in single-threaded code (`Rc<T>` + `RefCell<T>`) vs. multi-threaded code (`Arc<T>` + `Mutex<T>` / `RwLock<T>`).
- Spawn OS threads (`std::thread::spawn`) and transfer ownership with `move` closures.
- Communicate between threads using channels (`std::sync::mpsc`).
- Explain the `Send` and `Sync` marker traits and avoid deadlocks.

---

## Prerequisites

- L2 Modules (04–06) and Project 02.

---

## Concept Explanations

### 1. Smart Pointers Overview
| Type | Ownership | Thread-Safe? | Mutability | Use Case |
| :--- | :--- | :--- | :--- | :--- |
| `Box<T>` | Single owner | Yes | Standard (`mut`) | Heap-allocate large/recursive data, `Box<dyn Trait>` |
| `Rc<T>` | Shared (ref-counted) | **No** | Immutable | Shared graph/tree nodes on one thread |
| `RefCell<T>` | Single owner | **No** | Interior mutability (runtime borrow check) | Mock objects, mutating behind `&self` |
| `Arc<T>` | Shared (atomic ref-count) | **Yes** | Immutable | Sharing read-only data across threads |
| `Mutex<T>` | Exclusive lock | **Yes** | Interior mutability (blocking lock) | Mutating shared state across threads |
| `RwLock<T>` | Many readers OR 1 writer | **Yes** | Interior mutability | Read-heavy concurrent caches/stores |

### 2. `Arc<Mutex<T>>` Pattern
Because `std::thread::spawn` requires closures to be `'static` (threads may outlive the function that spawned them), you cannot pass a local `&mut count` reference into a thread.
Instead:
1. Wrap the state in `Arc::new(Mutex::new(state))`.
2. Call `Arc::clone(&shared)` before each `thread::spawn(move || { ... })`.
3. Inside the thread, call `.lock()` to obtain a `MutexGuard<T>`. The lock is **automatically released** when the `MutexGuard` is dropped at the end of its scope (RAII—no `try { ... } finally { unlock() }` needed!).

### 3. Message Passing (`mpsc`)
`std::sync::mpsc::channel()` creates a Multiple-Producer, Single-Consumer channel `(tx, rx)`.
Clone `tx` for each producer thread; the consumer iterates `for msg in rx { ... }` until all `tx` senders are dropped.

### 4. `Send` and `Sync`
- **`Send`:** Safe to transfer ownership of a value to another thread (`Rc<T>` is `!Send` because its reference count is non-atomic).
- **`Sync`:** Safe to share a reference `&T` across threads (`T` is `Sync` iff `&T` is `Send`). `RefCell<T>` is `!Sync`.

### 5. Common Compiler Errors & How to Fix Them

#### Error `E0277`: `Rc<T>` cannot be sent between threads safely
```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
```
**Fix:** Replace `Rc<T>` with `Arc<T>` (Atomic Reference Counted).

#### Error `E0597`: Temporary `MutexGuard` dropped too late
When returning `*completed.lock().unwrap()` as the final expression of a block, the temporary `MutexGuard` borrows `completed`, which is dropped at the end of the function scope.
**Fix:** Bind the dereferenced value to a local variable first:
```rust
let total = *completed.lock().expect("mutex poisoned");
total
```

---

## Code Examples

### Example 1: Producer/Consumer with `mpsc`
```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for id in 1..=3 {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            tx_clone.send(format!("event from worker {id}")).unwrap();
        });
    }
    drop(tx); // Drop original sender so `rx` knows when all producers finish

    for msg in rx {
        println!("Received: {msg}");
    }
}
```
**Expected Output (order may vary across runs):**
```text
Received: event from worker 1
Received: event from worker 2
Received: event from worker 3
```

---

## Runnable Exercises

```bash
cd modules/07-smart-pointers-and-concurrency/lab-01-worker-pool
cargo run
cargo test
```

**Expected Output (`cargo run`, worker order may vary):**
```text
Worker processed job 1
Worker processed job 2
Worker processed job 3
Worker processed job 4
Final completed count: 4
```

Complete [Lab 01: Multi-Threaded Worker Pool](lab-01-worker-pool/README.md).

---

## Independent Assignments

1. Spawn 4 threads that each increment a shared `Arc<Mutex<u32>>` 1,000 times and assert the final count is `4000`.
2. Build a `mpsc` pipeline where 3 producer threads send numbers and the main thread computes their sum.

## Challenge Problems

- Implement a fixed-size `ThreadPool` (`ThreadPool::new(4)`) using `Arc<Mutex<mpsc::Receiver<Job>>>` and join all workers cleanly in `impl Drop for ThreadPool`.

## Acceptance Criteria

- Zero `unsafe` code, zero data races.
- `cargo test` and `cargo clippy` pass with zero warnings.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. Why does `Rc<T>` fail to compile when moved into `std::thread::spawn`?
2. What is the difference between `Send` and `Sync`?
3. Why does `MutexGuard` prevent forgetting to unlock a mutex?

### 2. Code-Reading Exercise
In Example 1 above, what happens if you forget `drop(tx);` before `for msg in rx`?

### 3. Debugging Exercise
Why can this cause a deadlock?
```rust
let lock = shared.lock().unwrap();
let second_lock = shared.lock().unwrap();
```

### 4. Implementation Task
Use `Arc<RwLock<Vec<String>>>` to spawn 3 reader threads and 1 writer thread safely.

### 5. Final Practical Assessment
Complete all tasks in [Lab 01](lab-01-worker-pool/README.md).

---

## Official Documentation References

- [The Rust Book — Ch. 15: Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [The Rust Book — Ch. 16: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
