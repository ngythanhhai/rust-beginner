//! Reference solutions for lesson 01. Compare with yours AFTER your tests pass.

pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn fizzbuzz(n: u32) -> String {
    if n % 15 == 0 {
        String::from("FizzBuzz")
    } else if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        n.to_string()
    }
}

pub fn sum_of_squares(n: u64) -> u64 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i * i;
    }
    sum
}

pub fn collatz_steps(n: u64) -> u32 {
    // Shadow the immutable parameter with a mutable local copy.
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

pub fn min_max(values: [i32; 5]) -> (i32, i32) {
    let mut min = values[0];
    let mut max = values[0];
    for v in values {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    (min, max)
}

pub fn saturating_add_u8(a: u8, b: u8) -> u8 {
    // Long way: let sum = a as u16 + b as u16; if sum > 255 { 255 } else { sum as u8 }
    a.saturating_add(b)
}
