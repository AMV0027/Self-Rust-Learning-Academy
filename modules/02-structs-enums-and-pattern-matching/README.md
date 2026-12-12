# Module 02: Structs, Enums, and Pattern Matching (L1: Foundational)

## Overview

Rust has no `class` keyword and no implementation inheritance. Instead, it separates **data** (`struct` and `enum`) from **behavior** (`impl` blocks), and replaces `null`/`undefined` with `Option<T>` and `switch` statements with exhaustive `match` expressions.

---

## Learning Objectives

By the end of this module, you will be able to:
- Define `struct`s (named-field, tuple, and unit structs) and derive common traits (`Debug`, `PartialEq`, `Clone`).
- Implement methods (`&self`, `&mut self`, `self`) and associated functions (`Self::new(...)`).
- Model algebraic data types with `enum`s whose variants hold different payloads.
- Eliminate null-pointer bugs using `Option<T>` and combinators (`unwrap_or`, `map`, `and_then`).
- Write exhaustive `match` expressions and concise `if let` / `let ... else` bindings.

---

## Prerequisites

- [Module 01: Ownership and Borrowing](../01-ownership-and-borrowing/README.md)

---

## Concept Explanations

### 1. Structs & `impl` Blocks vs. JavaScript Classes

In JavaScript, a class bundles state, constructor, and methods, and `this` is dynamically bound.
In Rust:
- `struct` defines the exact memory layout of the fields.
- `impl` attaches functions to that type.
- The first parameter explicitly states how the instance is accessed:
  - `&self`: read-only borrow (like a getter).
  - `&mut self`: exclusive mutable borrow (like a setter/mutator).
  - `self`: takes ownership and consumes the struct (useful for builders or state transitions).
  - No `self`: an **associated function** (like a static method, e.g., `User::new(...)`).

### 2. Enums (Tagged Unions) & Making Invalid States Unrepresentable

In TypeScript, you use discriminated unions:
```ts
type JobStatus =
  | { kind: "pending" }
  | { kind: "running"; progress: number }
  | { kind: "failed"; reason: string };
```
In Rust, this is a native, zero-overhead `enum`:
```rust
#[derive(Debug, PartialEq)]
enum JobStatus {
    Pending,
    Running { progress: u8 },
    Failed(String),
}
```
Unlike `switch` in JS (where forgetting a `case` silently falls through), `match` in Rust is **exhaustive**: the compiler refuses to compile if you miss a variant.

### 3. `Option<T>` — No `null` in Rust

Rust does not have `null` or `undefined`. A value that might be absent has type `Option<T>`:
```rust
enum Option<T> {
    Some(T),
    None,
}
```
You **cannot** use an `Option<i32>` where an `i32` is expected; you must explicitly unwrap or pattern-match it.

### 4. Common Compiler Errors & How to Fix Them

#### Error `E0004`: Non-exhaustive patterns
```text
error[E0004]: non-exhaustive patterns: `TaskStatus::Completed` not covered
 --> src/main.rs:15:15
  |
15 |         match self.status {
  |               ^^^^^^^^^^^ pattern `TaskStatus::Completed` not covered
```
**Fix:** Add the missing arm `TaskStatus::Completed => ...`. Prefer explicit arms over `_ =>` so future enum variants trigger compiler reminders.

#### Error `E0596`: Cannot borrow `*self` as mutable
Happens when a method tries to mutate `self.field` but its signature is `(&self)` instead of `(&mut self)`, or when the caller declared `let task = Task::new(...)` without `mut`.
**Fix:** Change the method receiver to `&mut self` and the binding to `let mut task`.

---

## Code Examples

### Example 1: Structs, `Option<T>`, and `if let`
```rust
#[derive(Debug)]
struct User {
    name: String,
    email: Option<String>,
}

impl User {
    fn new(name: &str, email: Option<&str>) -> Self {
        Self {
            name: name.to_string(),
            email: email.map(str::to_string),
        }
    }

    fn contact(&self) -> String {
        if let Some(addr) = &self.email {
            format!("{} <{}>", self.name, addr)
        } else {
            format!("{} (no email)", self.name)
        }
    }
}

fn main() {
    let alice = User::new("Alice", Some("alice@example.com"));
    let bob = User::new("Bob", None);
    println!("{}", alice.contact());
    println!("{}", bob.contact());
}
```
**Expected Output:**
```text
Alice <alice@example.com>
Bob (no email)
```

---

## Runnable Exercises

```bash
cd modules/02-structs-enums-and-pattern-matching/lab-01-task-state-machine
cargo run
cargo test
```

**Expected Output (`cargo run`):**
```text
Task #1: Build API -> Pending
Task #1: Build API -> InProgress (50%)
Task #1: Build API -> Completed
```

Complete [Lab 01: Task & Status State Machine](lab-01-task-state-machine/README.md).

---

## Independent Assignments

1. Create a `Rectangle` struct with `width: u32` and `height: u32`, and methods `square(size: u32) -> Self`, `area(&self) -> u32`, and `can_hold(&self, other: &Rectangle) -> bool`.
2. Model a `PaymentMethod` enum (`Cash`, `Card { last4: String }`, `Upi { id: String }`) and implement `describe(&self) -> String` using `match`.

## Challenge Problems

- Implement a `JsonValue` enum (`Null`, `Bool(bool)`, `Number(f64)`, `Text(String)`, `Array(Vec<JsonValue>)`) with a recursive `type_name(&self) -> &'static str` and `is_truthy(&self) -> bool` method.

## Acceptance Criteria

- Exhaustive `match` expressions (avoid `_ =>` catch-alls where variants are finite).
- `cargo test` and `cargo clippy` pass with zero warnings.

---

## Knowledge Assessment

### 1. Conceptual Questions
1. When should a method take `&self` vs. `&mut self` vs. `self`?
2. How does `Option<T>` eliminate null-pointer exceptions at compile time?
3. When is `if let` preferable to a full `match`?

### 2. Code-Reading Exercise
What does this print?
```rust
let x: Option<i32> = Some(4);
let y = x.map(|n| n * 2).unwrap_or(0);
println!("{y}");
```

### 3. Debugging Exercise
Why does this fail to compile, and how do you fix it?
```rust
let maybe_num: Option<i32> = Some(5);
let sum = maybe_num + 1;
```

### 4. Implementation Task
Write `safe_divide(a: f64, b: f64) -> Option<f64>` that returns `None` when `b == 0.0`, and `Some(a / b)` otherwise. Test both cases.

### 5. Final Practical Assessment
Complete all tasks in [Lab 01](lab-01-task-state-machine/README.md) with `cargo test` passing.

---

## Official Documentation References

- [The Rust Book — Ch. 5: Using Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book — Ch. 6: Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
