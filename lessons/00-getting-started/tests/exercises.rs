use l00_getting_started::*;

#[test]
fn ex01_answer() {
    assert_eq!(answer(), 42);
}

#[test]
fn ex02_add() {
    assert_eq!(add(2, 3), 5);
    assert_eq!(add(-4, 4), 0);
    assert_eq!(add(-10, -5), -15);
}

#[test]
fn ex03_greet() {
    assert_eq!(greet("Ferris"), "Hello, Ferris!");
    assert_eq!(greet("Rustacean"), "Hello, Rustacean!");
}

#[test]
fn ex04_count_in_range() {
    let values = Vec::from([1, 5, 7, 10, 15]);
    assert_eq!(count_in_range(&values, 5, 10), 3);
    assert_eq!(count_in_range(&values, 100, 200), 0);
    assert_eq!(count_in_range(&Vec::new(), 0, 100), 0);
}
