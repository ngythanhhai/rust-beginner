use l01_syntax_tour::*;

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn ex01_celsius_to_fahrenheit() {
    assert!(approx_eq(celsius_to_fahrenheit(0.0), 32.0));
    assert!(approx_eq(celsius_to_fahrenheit(100.0), 212.0));
    assert!(approx_eq(celsius_to_fahrenheit(-40.0), -40.0));
    assert!(approx_eq(celsius_to_fahrenheit(37.0), 98.6));
}

#[test]
fn ex02_is_leap_year() {
    assert!(is_leap_year(2000));
    assert!(is_leap_year(2024));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2023));
}

#[test]
fn ex03_fizzbuzz() {
    assert_eq!(fizzbuzz(1), "1");
    assert_eq!(fizzbuzz(3), "Fizz");
    assert_eq!(fizzbuzz(5), "Buzz");
    assert_eq!(fizzbuzz(15), "FizzBuzz");
    assert_eq!(fizzbuzz(98), "98");
}

#[test]
fn ex04_sum_of_squares() {
    assert_eq!(sum_of_squares(0), 0);
    assert_eq!(sum_of_squares(3), 14);
    assert_eq!(sum_of_squares(10), 385);
    assert_eq!(sum_of_squares(1_000), 333_833_500);
}

#[test]
fn ex05_collatz_steps() {
    assert_eq!(collatz_steps(1), 0);
    assert_eq!(collatz_steps(2), 1);
    assert_eq!(collatz_steps(6), 8);
    assert_eq!(collatz_steps(27), 111);
}

#[test]
fn ex06_min_max() {
    assert_eq!(min_max([3, -7, 12, 0, 5]), (-7, 12));
    assert_eq!(min_max([1, 1, 1, 1, 1]), (1, 1));
    assert_eq!(min_max([5, 4, 3, 2, 1]), (1, 5));
}

#[test]
fn ex07_saturating_add_u8() {
    assert_eq!(saturating_add_u8(1, 2), 3);
    assert_eq!(saturating_add_u8(200, 55), 255);
    assert_eq!(saturating_add_u8(200, 100), 255);
    assert_eq!(saturating_add_u8(255, 255), 255);
}
