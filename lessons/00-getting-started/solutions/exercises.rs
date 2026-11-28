//! Reference solutions for lesson 00. Compare with yours AFTER your tests pass.

pub fn answer() -> u32 {
    42
}

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

// What clippy asked for:
// - `&Vec<i32>` -> `&[i32]`: accept any slice, not only a Vec (clippy::ptr_arg)
// - `cond == true` -> `cond` (clippy::bool_comparison)
// - `count = count + 1` -> `count += 1` (clippy::assign_op_pattern)
// - `return count;` at the end -> `count` (clippy::needless_return)
// Bonus, not required by clippy here: `(low..=high).contains(v)` reads like the spec.
// Lesson 12 shows the iterator version: `values.iter().filter(..).count()`.
pub fn count_in_range(values: &[i32], low: i32, high: i32) -> usize {
    let mut count = 0;
    for v in values {
        if (low..=high).contains(v) {
            count += 1;
        }
    }
    count
}
