//! Run with: cargo run --example expressions
//! Try: add a `;` after `a + 1` below, run again, and read the error.

fn main() {
    // A block is an expression: its value is the last expression inside it.
    let y = {
        let a = 3;
        a + 1
    };

    // `if` is an expression too. Rust has no ternary operator because it doesn't need one.
    let parity = if y % 2 == 0 { "even" } else { "odd" };

    // Shadowing: a new binding with the same name, here even with a different type.
    let input = "  42 ";
    let input = input.trim();
    let input: i32 = input.parse().expect("not a number"); // `expect` is covered in lesson 07

    const MAX_USERS: u32 = 10_000;

    println!("y = {y}, parity = {parity}, input + 1 = {}", input + 1);
    println!("area(3, 4) = {}, MAX_USERS = {MAX_USERS}", area(3, 4));
}

fn area(width: u32, height: u32) -> u32 {
    width * height // no `;`: this is the return value
}
