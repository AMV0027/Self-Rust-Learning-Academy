# Lab 01: Generic In-Memory Cache & Repository Trait

- **Difficulty Level:** L2 (Intermediate)
- **Estimated Completion Time:** 60 minutes

## Learning Objectives
- Define a generic `Repository<T>` trait.
- Implement it for an in-memory `HashMap<u32, T>` store.
- Understand why `Option<&T>` avoids requiring `T: Clone`.

## Prerequisites
- [Module 05 README](README.md)

## Concept Explanation
In backend architecture, a Repository trait decouples business logic from storage (in-memory `HashMap` in tests, Postgres in production).

## Practical Examples
Inspect `src/main.rs`:
- `trait Repository<T>`: defines `save` and `find_by_id` generically over any entity `T`.
- `impl<T> Repository<T> for InMemoryRepo<T>`: implements the trait for all `T` without extra bounds because `HashMap::insert` and `HashMap::get` don't need to clone or compare `T`.
- In `test_save_and_find`, `repo.find_by_id(10).map(|u| u.name.as_str())` transforms `Option<&User>` into `Option<&str>` cleanly.

## Guided Exercises
1. Run `cargo run` and `cargo test`.
2. Notice that `User` does not implement `Clone`, yet `InMemoryRepo<User>` works seamlessly.

## Independent Tasks
1. Add `fn delete(&mut self, id: u32) -> Option<T>;` to `Repository<T>` and implement it using `self.items.remove(&id)`.
2. Write a unit test `test_delete` verifying both existing and missing IDs.

## Challenge Exercises
- Generalize `Repository<K, V>` over both key `K` and value `V` (requiring `K: Eq + std::hash::Hash` on `InMemoryRepo<K, V>`).

## Expected Behavior
```text
Saved user #1: Alice
Found: Some(User { id: 1, name: "Alice" })
```

## Acceptance Criteria
- `cargo test` passes all existing and newly added tests.
- `cargo clippy` passes with zero warnings.

## Common Mistakes
- Adding unnecessary trait bounds like `T: Clone` on `InMemoryRepo<T>` when returning `&T` is sufficient.
- Forgetting `Eq + Hash` when generalizing the key type `K` in `HashMap<K, V>`.

## Knowledge Check
- Why does `InMemoryRepo<T>` not require `T: Clone` to return `Option<&T>`?

## Further Reading
- [Traits: Defining Shared Behavior](https://doc.rust-lang.org/book/ch10-02-traits.html)
