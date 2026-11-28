# Lesson 01 — Syntax Tour for Programmers

[English](README.md) | [Tiếng Việt](README_vi.md)

> **Time:** ~2–3 h · **Prerequisites:** [Lesson 00](../00-getting-started/README.md) · **Run:** `cargo test` in this folder

You already know variables, functions and loops. This lesson moves fast through Rust's syntax and spends its time on the parts that behave differently from what you're used to.

## Goals

After this lesson you can:

- explain why bindings are immutable by default, and when shadowing is better than `mut`
- choose a numeric type and convert between types explicitly and safely
- use blocks, `if` and `loop` as expressions that produce values
- loop over ranges and arrays, and break out of nested loops
- recognize the compiler errors E0384, E0308 and E0317

## Mental model shift

- **Immutable by default.** `let x = 5;` behaves like `const` in JS or `final` in Java. Mutation is opt-in with `mut`.
- **Almost everything is an expression.** Blocks, `if`, `match` and `loop` produce values. A trailing `;` turns an expression into a statement and discards its value.
- **No implicit conversions.** `i32 + i64` doesn't compile, and neither does `if 1 { }`. You convert explicitly.
- **Integer overflow is a bug, not a feature.** Debug builds panic on overflow. When you want wrapping or saturating arithmetic, you ask for it.
- **Types are inferred inside functions, but signatures are always explicit.**

## Concepts

### 1. Bindings, mutability, shadowing

```rust
let x = 5;           // immutable
// x = 6;            // error[E0384]: cannot assign twice to immutable variable
let mut y = 5;       // mutable
y += 1;

let input = "  42 ";
let input = input.trim();                      // shadowing: a new binding...
let input: i32 = input.parse().expect("NaN");  // ...that can even change type

const MAX_USERS: u32 = 10_000; // compile-time constant, type annotation required
```

`mut` lets you change the value of the **same** variable. Shadowing creates a **new** variable with the same name, which may have a different type. Shadowing is idiomatic when you transform a value step by step (trim, parse, validate), so you don't need names like `input_str` and `input_num`. (`.expect()` is explained in lesson 07.)

### 2. Scalar and compound types

| Type | Examples | Notes |
| --- | --- | --- |
| `i8` … `i128`, `isize` | `-5`, `1_000_000` | signed; the default integer is `i32` |
| `u8` … `u128`, `usize` | `255u8`, `0xff`, `0b1010` | unsigned; `usize` is for indexes and lengths |
| `f32`, `f64` | `2.5`, `1e-3` | the default float is `f64` |
| `bool` | `true`, `false` | |
| `char` | `'a'`, `'é'`, `'🦀'` | a 4-byte Unicode scalar value, not a byte |
| tuple | `(1, "a", true)` | `t.0`; destructure with `let (a, b, c) = t;` |
| array | `[1, 2, 3]`, `[0; 5]` | fixed length, part of the type: `[i32; 3]` |

`()` — "unit", the empty tuple — is what a function returns when it returns nothing, like `void`.

### 3. Explicit conversions

```rust
let a: i32 = 300;
let b: i64 = i64::from(a);   // lossless, always succeeds (or: let b: i64 = a.into();)
let c = u8::try_from(a);     // Err(..): 300 doesn't fit in a u8 — the safe way
let d = a as u8;             // 44: `as` silently truncates!
```

Rule of thumb: `From` / `into()` for lossless conversions, `try_from` when the conversion can fail, `as` only when you really want the low-level behavior. Run `cargo run --example numbers` to see more.

### 4. Integer overflow

```rust
let x: u8 = 255;
x.checked_add(1)      // None
x.wrapping_add(1)     // 0
x.saturating_add(1)   // 255
x.overflowing_add(1)  // (0, true)
x + 1                 // debug build: panic! release build: 0
```

Compare a debug and a release build:

```bash
cargo run --example numbers
cargo run --release --example numbers
```

### 5. Functions and expressions

```rust
fn area(width: u32, height: u32) -> u32 {
    width * height     // no `;`: this is the return value
}
```

- Parameter and return types are mandatory.
- `return` exists for early exits; the final expression is the idiomatic way to return.

```rust
let y = {
    let a = 3;
    a + 1              // the value of the block: 4
};
let label = if y > 3 { "big" } else { "small" };  // no ternary operator in Rust
```

Run `cargo run --example expressions`, then add a `;` after `a + 1` and read the error.

### 6. Control flow

```rust
// `loop` + `break` with a value
let mut n = 0;
let result = loop {
    n += 1;
    if n == 10 {
        break n * 2;
    }
};

for i in 0..3 {}              // 0, 1, 2
for i in (1..=3).rev() {}     // 3, 2, 1
for (i, lang) in ["Rust", "Go"].iter().enumerate() {}

// a label lets `break` leave the outer loop
'outer: for x in 0..10 {
    for y in 0..10 {
        if x * y == 42 {
            break 'outer;
        }
    }
}
```

- There is no C-style `for (i = 0; i < n; i++)` and no `++` operator: write `i += 1`.
- `while` works as you'd expect.
- Conditions must be `bool`. There's no truthiness: write `if !s.is_empty()`, not `if s`.

Run `cargo run --example loops`.

### 7. Printing and formatting

```rust
let name = "Ferris";
println!("Hello, {name}!");          // inline variable
println!("{} + {} = {}", 1, 2, 1 + 2);
println!("{:?}", (1, "a"));          // Debug format
println!("{:#?}", [1, 2, 3]);        // pretty Debug
println!("[{:>8.2}]", 1234.5678);    // [ 1234.57]: width 8, 2 decimals, right-aligned
let s = format!("{name} is {}", 7);  // same syntax, returns a String
```

`println!` ends with `!` because it is a macro (lesson 17). Format strings are checked at compile time: a missing argument is a compile error, not a runtime surprise.

## Coming from other languages

| You write | In Rust |
| --- | --- |
| JS `let` / `const` | `let mut` / `let` |
| `cond ? a : b` | `if cond { a } else { b }` |
| `for (let i = 0; i < n; i++)` | `for i in 0..n` |
| `i++` | `i += 1` |
| Python `int` (unbounded) | fixed size: `i32`, `i64`, `u64`, ... |
| Python `-7 // 2` (floor) | `-7 / 2` truncates toward zero: `-3` |
| Java `(int) x` | `x as i32`, better `i32::try_from(x)` |
| Go `x := 5` | `let x = 5;` |
| `if (str)` truthiness | `if !s.is_empty()` |

## Common compiler errors

| Code | Meaning | Typical fix |
| --- | --- | --- |
| E0384 | assigning twice to an immutable binding | add `mut`, or shadow with `let` |
| E0308 | mismatched types | convert explicitly; look for a stray `;` |
| E0317 | `if` used as a value without `else` | add an `else` branch |
| E0425 | cannot find value in this scope | check spelling and scope |

`rustc --explain <code>` prints the full explanation of any error code.

## Check yourself

Predict first, then check by running the code in `sandbox/scratch` (`./scripts/sandbox.sh` creates it).

1. What does this print?

   ```rust
   let x = 5;
   let x = x + 1;
   {
       let x = x * 2;
       println!("{x}");
   }
   println!("{x}");
   ```

   <details><summary>Answer</summary>

   `12`, then `6`. The inner `let` shadows `x` only until the end of the block.
   </details>

2. Does this compile?

   ```rust
   fn double(x: i32) -> i32 {
       x * 2;
   }
   ```

   <details><summary>Answer</summary>

   No: E0308 mismatched types. The `;` turns the last expression into a statement, so the body evaluates to `()` instead of `i32`. The compiler suggests removing the semicolon.
   </details>

3. What happens here?

   ```rust
   let x: u8 = 255;
   let y = x + 1;
   ```

   <details><summary>Answer</summary>

   It doesn't compile: the compiler sees the overflow at compile time and reports "this arithmetic operation will overflow" (the `arithmetic_overflow` lint is an error by default). If the value came from runtime input, a debug build would panic and a release build would wrap to 0.
   </details>

4. What is the type of `n`?

   ```rust
   let n = if true { 1 } else { "one" };
   ```

   <details><summary>Answer</summary>

   It has none — it doesn't compile: E0308, "`if` and `else` have incompatible types". Both branches must produce the same type.
   </details>

5. What are `-7 / 2` and `-7 % 2` in Rust? How does Python differ?

   <details><summary>Answer</summary>

   `-3` and `-1`: integer division truncates toward zero. Python's `-7 // 2` is `-4` and `-7 % 2` is `1` (floor division).
   </details>

## Exercises

Open `src/exercises.rs`, replace each `todo!()`, and run the tests.

| # | Function | Practices |
| --- | --- | --- |
| ex01 | `celsius_to_fahrenheit` | functions, floats, expression return |
| ex02 | `is_leap_year` | boolean expressions |
| ex03 | `fizzbuzz` | `if` as an expression, `String` |
| ex04 | `sum_of_squares` | `for` over a range, `mut` |
| ex05 | `collatz_steps` | `while`, shadowing a parameter |
| ex06 | `min_max` | arrays, tuples |
| ex07 | `saturating_add_u8` | integer types, conversions, overflow |

```bash
cargo test          # all exercises
cargo test ex05     # one exercise
cargo clippy        # when everything passes
```

Timebox each exercise to ~15 minutes before asking for a hint. Open `solutions/` only after your tests pass, and compare.

## Learn with AI

**Before the exercises**

```text
I'm a <language> developer. What are the 3 Rust syntax differences from <language>
most likely to trip me up? Give a 3-line example for each.
```

```text
Why does Rust make variables immutable by default? What does it buy the compiler and me?
```

**When stuck:** `/hint 01 ex05` — the smallest useful hint, not the answer.

**After the tests pass:** `/review 01` for an idiomatic review, then `/quiz 01`.

**Go deeper**

```text
Show me what `x as u8`, `u8::try_from(x)` and `x.into()` do for x = -1, 255 and 256
(x: i32). Let me predict each result before you reveal it.
```

```text
Why does Rust panic on overflow in debug builds but wrap in release builds?
What is the trade-off?
```

**AI trap in this lesson:** AIs love to fix type mismatches with `as`. `as` truncates silently. Ask: "can this cast lose data? would `try_from` be better?"

## Checklist

- [ ] I can explain the difference between shadowing and `mut`
- [ ] I can explain why `x * 2;` as the last line of a function is an error
- [ ] I know when to use `as`, `into()` and `try_from()`
- [ ] I can name three ways to handle integer overflow explicitly
- [ ] I can write `loop`, `while` and `for` loops, and leave nested loops with a label
- [ ] All tests pass and `cargo clippy` is clean

## Further reading

- The Rust Book, chapter 3 — Common Programming Concepts: https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html
- Rust by Example — Primitives: https://doc.rust-lang.org/rust-by-example/primitives.html
- Rust by Example — Flow of control: https://doc.rust-lang.org/rust-by-example/flow_control.html
- `u8` methods (`checked_*`, `wrapping_*`, `saturating_*`): https://doc.rust-lang.org/std/primitive.u8.html
- `std::fmt` format syntax: https://doc.rust-lang.org/std/fmt/

**Next:** Lesson 02 — Ownership (planned, see the [curriculum](../../docs/curriculum.md))
