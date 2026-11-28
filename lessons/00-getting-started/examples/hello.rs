//! Run with: cargo run --example hello
//! Then break it on purpose (see README, section 5) and read the compiler error.

fn main() {
    let language = "Rust";
    let year: u32 = 2015;
    println!("Hello from {language}, stable since {year}!");
}
