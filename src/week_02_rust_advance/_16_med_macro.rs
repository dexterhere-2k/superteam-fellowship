// Define the square! macro here
// macro_rules! square { ... }
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}
fn compute(n: i32) -> i32 {
    square!(n)
}

pub fn test_square() {
    assert_eq!(square!(2), 4);
    assert_eq!(square!(3), 9);
}
