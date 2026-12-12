# Lab 01: Text Analyzer & Word Counter

- **Difficulty Level:** L1 (Foundational)
- **Estimated Completion Time:** 45 minutes

## Learning Objectives
- Pass string slices (`&str`) to functions without transferring ownership.
- Return a borrowed `&str` slice tied to the input text's lifetime.
- Write unit tests verifying edge cases (empty strings, whitespace-only strings).

## Prerequisites
- [Module 01 README](README.md)

## Concept Explanation
Accepting `&str` instead of `String` in read-only functions is idiomatic Rust: it works for both `&String` (via deref coercion) and string literals (`&'static str`) with zero heap allocations.

## Practical Examples
Inspect `src/main.rs`:
- `count_words(text: &str) -> usize`: `text.split_whitespace()` returns an iterator of `&str` slices (splitting on any Unicode whitespace and ignoring leading/trailing spaces), and `.count()` consumes it.
- `longest_word(text: &str) -> &str`: `.max_by_key(|word| word.len())` finds the longest `&str` slice; `.unwrap_or("")` safely handles empty input by returning an empty slice instead of panicking.
- Notice `sample` is a `String`, and we pass `&sample` to both functions—`sample` remains valid for both calls!

## Guided Exercises
1. Run `cargo run` and `cargo test`.
2. Verify why `test_longest_word` uses `"one three eleven"` (note: `max_by_key` returns the *last* element in case of a tie).

## Independent Tasks
1. Implement `count_chars_no_spaces(text: &str) -> usize` (hint: `.chars().filter(|c| !c.is_whitespace()).count()`).
2. Add a unit test `test_count_chars_no_spaces` covering `"a b c"`, `""`, and Unicode characters like `"🦀 rust"`.

## Challenge Exercises
- Implement `has_unique_words(text: &str) -> bool` (case-sensitive) using a `std::collections::HashSet<&str>`—notice how storing `&str` slices avoids allocating a `String` for every word!

## Expected Behavior
```text
Text: "Rust gives you memory safety without garbage collection"
Words: 8
Longest word: "collection"
```

## Acceptance Criteria
- `cargo test` passes all existing and newly added tests.
- No `.clone()` calls in `src/main.rs`.
- `cargo clippy` reports zero warnings.

## Common Mistakes
- Accepting `s: String` when you only need to read it (forces callers to move or clone).
- Using `.len()` on `&str` expecting character count—`.len()` returns **UTF-8 byte length**, whereas `.chars().count()` returns Unicode scalar count!

## Knowledge Check
- Why can you pass `&sample` (which has type `&String`) to `count_words(text: &str)`?
- What is the difference between `s.len()` and `s.chars().count()`?

## Further Reading
- [The Slice Type — The Rust Book](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [`str` Primitive Documentation](https://doc.rust-lang.org/std/primitive.str.html)
