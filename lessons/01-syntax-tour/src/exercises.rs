//! Lesson 01 exercises. Replace each `todo!()`, then run `cargo test`.
//! Run a single exercise with `cargo test ex03`.
#![allow(unused_variables)]

/// ex01: Convert Celsius to Fahrenheit: `F = C * 9 / 5 + 32`.
/// Write the body as a single expression, without `return`.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    todo!()
}

/// ex02: Gregorian leap years: divisible by 4, except centuries, except every 400 years.
/// `2000` and `2024` are leap years; `1900` and `2023` are not.
pub fn is_leap_year(year: u32) -> bool {
    todo!()
}

/// ex03: Return `"Fizz"` for multiples of 3, `"Buzz"` for multiples of 5,
/// `"FizzBuzz"` for multiples of both, otherwise the number itself as text.
/// Use `if` as an expression. Useful: `n.to_string()`, `String::from("Fizz")`.
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

/// ex04: Return `1² + 2² + ... + n²` using a `for` loop over a range (not the closed formula).
pub fn sum_of_squares(n: u64) -> u64 {
    todo!()
}

/// ex05: Collatz step: if `n` is even, `n / 2`, otherwise `3n + 1`.
/// Count the steps until `n` reaches 1: `collatz_steps(1) == 0`, `collatz_steps(6) == 8`.
/// You may assume `n >= 1`. Parameters are immutable: how do you get a mutable `n`?
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

/// ex06: Return `(min, max)` of the array, in a single pass over it.
pub fn min_max(values: [i32; 5]) -> (i32, i32) {
    todo!()
}

/// ex07: Add two `u8` values. If the sum does not fit in a `u8`, return `u8::MAX`.
/// It must never panic. First solve it by converting to a wider type,
/// then find the one-line std method that does exactly this.
pub fn saturating_add_u8(a: u8, b: u8) -> u8 {
    todo!()
}
