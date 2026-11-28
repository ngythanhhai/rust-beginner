//! Run with: cargo run --example numbers
//! Then compare with an optimized build: cargo run --release --example numbers

use std::hint::black_box;

fn main() {
    // No implicit conversions: you pick how a value changes type.
    let small: i32 = 300;
    let wide: i64 = i64::from(small); // lossless, always succeeds
    let checked = u8::try_from(small); // fails: 300 doesn't fit in a u8
    let truncated = small as u8; // 300 % 256 = 44, silently!
    println!("from: {wide}, try_from: {checked:?}, as: {truncated}");
    println!("-1i32 as u32 = {}", -1i32 as u32);
    println!("3.99 as i32  = {}", 3.99_f64 as i32);
    println!("-7 / 2 = {}, -7 % 2 = {}", -7 / 2, -7 % 2);

    // Overflow: say explicitly what you want. (`Some`/`None` is `Option`, lesson 05.)
    // `black_box` hides the value from the optimizer, as if it came from user input.
    let x: u8 = black_box(255);
    println!("checked_add:     {:?}", x.checked_add(1));
    println!("wrapping_add:    {}", x.wrapping_add(1));
    println!("saturating_add:  {}", x.saturating_add(1));
    println!("overflowing_add: {:?}", x.overflowing_add(1));

    // Plain `+`: panics in a debug build, wraps around to 0 in a release build.
    let y = x + 1;
    println!("plain +:         {y}");
}
