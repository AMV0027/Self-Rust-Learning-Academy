# Module 01: Ownership and Borrowing (L1: Foundational)

## Overview

Ownership is Rust's defining innovation. It guarantees memory safety and thread safety **at compile time without a garbage collector** (unlike JavaScript's V8 GC or Go's GC). Understanding **Stack vs. Heap**, **Move semantics**, **Borrowing**, and **Slices** is the foundation for every Rust program you will ever write.

---

## Learning Objectives

By the end of this module, you will be able to:
- Distinguish between **Stack** memory (fixed size, LIFO, fast) and **Heap** memory (dynamic size, pointer-indirected).
- Explain Rust's three ownership rules and why **Move** prevents double-free bugs.
- Contrast `Copy` types (`i32`, `bool`) with `Move` types (`String`, `Vec<T>`).
- Use **immutable references (`&T`)** and **mutable references (`&mut T`)** according to the borrow checker's aliasing rules.
- Pass **slices** (`&str`, `&[T]`) instead of owning types to write flexible, zero-copy APIs.
- Resolve `E0382` (use of moved value) and `E0502` (cannot borrow as mutable because also borrowed as immutable).

---

## Prerequisites

- [Module 00: Toolchain and Basics](../00-toolchain-and-basics/README.md)

---

## Concept Explanations

### 1. JavaScript GC vs. Rust Ownership
In JavaScript:
```js
let a = { name: "Alice" };
let b = a; // Both `a` and `b` point to the same heap object; V8 GC frees it later.
```
If Rust allowed two variables to own the same heap buffer (`String`) and both freed it when leaving scope, that would cause a **double-free** security vulnerability.

Instead, Rust enforces **three rules**:
1. Every value in Rust has a single **owner**.
2. There can only be **one owner at a time**.
3. When the owner goes out of scope, the value is **dropped** (freed deterministically).

### 2. Move Semantics vs. `Copy`
- **Stack-only types** (`i32`, `f64`, `bool`, `char`, tuples of `Copy` types) implement the `Copy` trait. `let b = a;` duplicates the bits on the stack—both `a` and `b` remain valid.
- **Heap-owning types** (`String`, `Vec<T>`) **move** on assignment:
```text
Stack (`s1`)                  Heap
[ptr | len: 5 | cap: 5]  -->  ['h','e','l','l','o']

After `let s2 = s1;`:
`s1` is invalidated (moved). `s2` now owns the pointer.
```
If you truly want a deep heap copy, you must call `.clone()` explicitly—making expensive allocations visible in code review.

### 3. Borrowing & The Aliasing Rule
Instead of transferring ownership to a function and returning it back, you **borrow** a reference (`&T` or `&mut T`):
- **Rule:** At any given point in time, you can have **EITHER**:
  - Any number of **immutable (shared) references (`&T`)**, **OR**
  - **One mutable (exclusive) reference (`&mut T`)**.
- **Why?** Shared + mutable access at the same time causes iterator invalidation and data races. Rust's **Non-Lexical Lifetimes (NLL)** end a borrow as soon as its last usage finishes, not necessarily at `}`.

### 4. Slices (`&str`, `&[T]`) & Deref Coercion
A slice is a fat pointer `(ptr, len)` borrowing a contiguous view into a `String` or `Vec<T>` without allocating:
- `&String` automatically coerces to `&str` (**deref coercion**).
- Always prefer `fn process(text: &str)` over `fn process(text: &String)` or `fn process(text: String)` when you only need to read text.

---

### 5. Common Compiler Errors & How to Fix Them

#### Error `E0382`: Borrow of moved value
```text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:4:16
  |
2 |     let s1 = String::from("hello");
3 |     let s2 = s1;
  |              -- value moved here
4 |     println!("{s1}");
  |                ^^ value borrowed here after move
```
**Fix:** Borrow `&s1` if you only need to read it (`let s2 = &s1;`), or `.clone()` if you genuinely need two independent owned `String`s.

#### Error `E0502`: Mutable & immutable borrow overlap
```text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
 --> src/main.rs:5:14
  |
3 |     let r1 = &s;
  |              -- immutable borrow occurs here
4 |     let r2 = &mut s;
  |              ^^^^^^ mutable borrow occurs here
5 |     println!("{r1}, {r2}");
  |                -- immutable borrow later used here
```
**Fix:** Finish using `r1` *before* creating `r2` (print `r1` before `let r2 = &mut s;`).

---

## Code Examples

### Example 1: Ownership, Borrowing, and Mutation
```rust
fn print_length(s: &str) {
    println!("'{s}' has {} bytes", s.len());
}

fn append_world(s: &mut String) {
    s.push_str(", world!");
}

fn main() {
    let mut greeting = String::from("Hello");
    print_length(&greeting);       // immutable borrow ends after this call
    append_world(&mut greeting);   // mutable borrow is now safe
    print_length(&greeting);
}
```
**Expected Output:**
```text
'Hello' has 5 bytes
'Hello, world!' has 13 bytes
```

---

## Runnable Exercises

```bash
cd modules/01-ownership-and-borrowing/lab-01-text-analyzer
cargo run
cargo test
```

**Expected Output (`cargo run`):**
```text
Text: "Rust gives you memory safety without garbage collection"
Words: 8
Longest word: "collection"
```

Complete [Lab 01: Text Analyzer & Word Counter](lab-01-text-analyzer/README.md).

---

## Independent Assignments

1. Write `first_word(s: &str) -> &str` that returns the slice up to the first space (or the whole string if there are no spaces).
2. Write `sanitize_in_place(s: &mut String)` that trims whitespace and converts to lowercase in place (hint: `*s = s.trim().to_lowercase();`).

## Challenge Problems

- Implement `deduplicate_adjacent(words: &mut Vec<String>)` that removes consecutive duplicate words in-place (hint: `Vec::dedup()` exists in `std`, but try implementing it with a loop or `retain` first!).

## Acceptance Criteria

- Read-only functions accept `&str` / `&[T]` rather than `String` / `Vec<T>`.
- Zero unnecessary `.clone()` calls.
- `cargo test` and `cargo clippy` pass with zero warnings.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. Why does `let b = a;` invalidate `a` when `a` is a `String`, but not when `a` is an `i32`?
2. Why does Rust forbid having a `&T` and a `&mut T` active at the same time?
3. What is the difference between `String` and `&str` in memory?

### 2. Code-Reading Exercise
Does this compile? Why or why not?
```rust
let mut data = vec![1, 2, 3];
let first = &data[0];
println!("First: {first}");
data.push(4);
println!("Data: {data:?}");
```

### 3. Debugging Exercise
Fix the compiler error without using `.clone()`:
```rust
fn take_and_print(s: String) {
    println!("{s}");
}
fn main() {
    let msg = String::from("hi");
    take_and_print(msg);
    println!("Again: {msg}");
}
```

### 4. Implementation Task
Write `second_word(s: &str) -> Option<&str>` that returns the second whitespace-separated word without allocating.

### 5. Final Practical Assessment
Complete all tasks and tests in [Lab 01](lab-01-text-analyzer/README.md).

---

## Official Documentation References

- [The Rust Book — Ch. 4: Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [The Rust Book — Ch. 4.3: The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
