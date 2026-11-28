//! Lesson 00 exercises. Replace each `todo!()`, then run `cargo test`.
//! Run a single exercise with `cargo test ex02`.
#![allow(unused_variables)]

/// ex01: Return the number 42.
/// The goal is the workflow: edit, save, `cargo test`, see red turn green.
pub fn answer() -> u32 {
    todo!()
}

/// ex02: Return the sum of `a` and `b`.
pub fn add(a: i32, b: i32) -> i32 {
    todo!()
}

/// ex03: Return a greeting: `greet("Ferris")` returns `"Hello, Ferris!"`.
/// Hint: look up the `format!` macro.
pub fn greet(name: &str) -> String {
    todo!()
}

/// ex04: This function already passes its test, but it is not idiomatic Rust.
/// Run `cargo clippy`, read each warning, and fix the code until clippy is quiet.
/// Keep `cargo test ex04` green while you do it.
pub fn count_in_range(values: &Vec<i32>, low: i32, high: i32) -> usize {
    let mut count = 0;
    for v in values.iter() {
        if (*v >= low && *v <= high) == true {
            count = count + 1;
        }
    }
    return count;
}
