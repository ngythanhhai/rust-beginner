//! Run with: cargo run --example loops

fn main() {
    // `loop` runs forever until `break`, and `break` can carry a value out.
    let mut counter = 0;
    let doubled = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("doubled = {doubled}");

    // Ranges: `a..b` excludes b, `a..=b` includes it.
    for i in 0..3 {
        print!("{i} ");
    }
    println!();
    for i in (1..=3).rev() {
        print!("{i} ");
    }
    println!();

    // Index and value together.
    let langs = ["Rust", "Go", "Python"];
    for (i, lang) in langs.iter().enumerate() {
        println!("{i}: {lang}");
    }

    // A label lets `break` leave the outer loop directly.
    let mut found = (0, 0);
    'outer: for x in 1..10 {
        for y in 1..10 {
            if x * y == 42 {
                found = (x, y);
                break 'outer;
            }
        }
    }
    println!("first pair with x * y == 42: {found:?}");

    // `while` works as you'd expect. Conditions must be `bool`: no truthy/falsy values.
    let mut n = 3;
    while n > 0 {
        print!("{n}... ");
        n -= 1;
    }
    println!("liftoff!");
}
