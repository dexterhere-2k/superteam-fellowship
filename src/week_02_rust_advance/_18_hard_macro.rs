macro_rules! sum {
    () => { 0 };
    ($a:expr) => { $a };
    ($a:expr, $($rest:expr),+ $(,)?) => { $a + sum!($($rest),+) };
}

fn total(a: i32, b: i32, c: i32) -> i32 {
    sum!(a, b, c)
}
