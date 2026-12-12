# Module 05: Generics, Traits, and Lifetimes (L2: Intermediate)

## Overview

Traits are Rust's primary mechanism for **polymorphism and shared behavior** (analogous to TypeScript interfaces, but without inheritance or runtime overhead). Combined with **generics (`<T>`)** and **lifetimes (`'a`)**, they let you build reusable, type-safe abstractions that compile to specialized machine code (**monomorphization**).

---

## Learning Objectives

By the end of this module, you will be able to:
- Write generic functions, structs, and enums (`<T>`, `<K, V>`).
- Define traits and implement them for custom types (`impl Trait for Type`).
- Constrain generics with trait bounds (`T: Display + Clone` or `where` clauses).
- Contrast static dispatch (`impl Trait` / `<T: Trait>`) with dynamic dispatch (`Box<dyn Trait>`).
- Annotate **lifetimes (`'a`)** in functions and structs when the borrow checker needs explicit relationships.

---

## Prerequisites

- [Module 04: Modules, Crates, and Testing](../04-modules-crates-and-testing/README.md)

---

## Concept Explanations

### 1. Generics & Monomorphization (Zero Runtime Cost)
When you write `fn largest<T: PartialOrd>(list: &[T]) -> &T`, Rust generates specialized machine code for each concrete type (`i32`, `f64`, etc.) at compile time. There is no boxing or virtual-table lookup unless you explicitly opt into `dyn Trait`.

### 2. Traits vs. TypeScript Interfaces
- In TypeScript, interfaces are structural and erased at runtime.
- In Rust, traits are **nominal** (a type only implements a trait if you write `impl MyTrait for MyType`), and can include **default method implementations** and **associated types**.
- **Coherence (Orphan Rule):** You can implement a trait for a type only if *either* the trait *or* the type is local to your crate.

### 3. Static (`<T: Trait>`) vs. Dynamic (`dyn Trait`) Dispatch
- `<T: Summary>` or `impl Summary`: **Static dispatch** (inlined, fastest, homogeneous collections only).
- `Box<dyn Summary>` or `&dyn Summary`: **Dynamic dispatch** (vtable pointer, allows a `Vec<Box<dyn Summary>>` holding mixed concrete types).

### 4. Lifetimes (`'a`) — Why They Exist
Lifetimes do **not** change how long a value lives; they **describe relationships** between input and output references so the compiler can prove there are no dangling pointers.
- **Elision Rules:** For simple signatures like `fn first_word(s: &str) -> &str`, the compiler infers `fn first_word<'a>(s: &'a str) -> &'a str`.
- **When you must annotate:** When there are multiple input reference lifetimes and an output reference:
  ```rust
  fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
      if x.len() >= y.len() { x } else { y }
  }
  ```
- **Lifetimes in Structs:** If a struct holds a reference instead of owning a `String`, it must carry a lifetime parameter:
  ```rust
  struct Excerpt<'a> {
      part: &'a str,
  }
  ```

### 5. Common Compiler Errors & How to Fix Them

#### Error `E0277`: The trait bound `T: ...` is not satisfied
```text
error[E0277]: `User` doesn't implement `std::fmt::Display`
```
**Fix:** Implement `std::fmt::Display` for `User`, or use `{:?}` with `#[derive(Debug)]` for developer-facing output.

#### Error `E0106`: Missing lifetime specifier
```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn pick(a: &str, b: &str) -> &str {
  |            ----     ----     ^ expected named lifetime parameter
```
**Fix:** Annotate `fn pick<'a>(a: &'a str, b: &'a str) -> &'a str`.

---

## Code Examples

### Example 1: Trait Bounds & `Display`
```rust
use std::fmt;

struct Invoice {
    id: u32,
    total_cents: u64,
}

impl fmt::Display for Invoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invoice #{}: ${:.2}", self.id, self.total_cents as f64 / 100.0)
    }
}

fn print_receipt<T: fmt::Display>(item: &T) {
    println!("RECEIPT -> {item}");
}

fn main() {
    let inv = Invoice { id: 101, total_cents: 2499 };
    print_receipt(&inv);
}
```
**Expected Output:**
```text
RECEIPT -> Invoice #101: $24.99
```

---

## Runnable Exercises

```bash
cd modules/05-generics-traits-and-lifetimes/lab-01-generic-repository
cargo run
cargo test
```

**Expected Output (`cargo run`):**
```text
Saved user #1: Alice
Found: Some(User { id: 1, name: "Alice" })
```

Complete [Lab 01: Generic In-Memory Cache & Repository Trait](lab-01-generic-repository/README.md).

---

## Independent Assignments

1. Implement a generic `Pair<T>` struct with `new(first: T, second: T) -> Self` and `max(&self) -> &T` where `T: PartialOrd`.
2. Implement a `struct Highlight<'a> { text: &'a str }` with a method `len(&self) -> usize` and verify it cannot outlive the underlying `String`.

## Challenge Problems

- Build a `Cache<K, V>` where `K: Eq + std::hash::Hash` with `get_or_insert_with<F: FnOnce() -> V>(&mut self, key: K, f: F) -> &V`.

## Acceptance Criteria

- `cargo test` and `cargo clippy` pass with zero warnings.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. What is monomorphization, and how does it differ from `dyn Trait`?
2. Why do lifetime annotations (`'a`) never extend a value's actual lifetime at runtime?
3. What is the Orphan Rule?

### 2. Code-Reading Exercise
Why does `InMemoryRepo<T>` in `lab-01` have `impl<T> InMemoryRepo<T>`? What does the first `<T>` declare vs. the second `<T>`?

### 3. Debugging Exercise
Fix the compiler error:
```rust
fn max_item<T>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
```

### 4. Implementation Task
Write a trait `Validate` with `fn validate(&self) -> Result<(), String>;` and implement it for an `Email(String)` struct.

### 5. Final Practical Assessment
Complete all tasks in [Lab 01](lab-01-generic-repository/README.md).

---

## Official Documentation References

- [The Rust Book — Ch. 10: Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/book/ch10-00-generic-types-traits-and-lifetimes.html)
