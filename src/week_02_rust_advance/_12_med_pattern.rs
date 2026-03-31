fn classify(n: i32) -> String {
    // Use @ bindings and match guards
    match n {
        0 => format!("zero"),
        N @ 1..=10 => format!("small: {N}"),
        N @ -10..=-1 => format!("neg small: {N}"),
        N @ _ => format!("big: {N}"),
    }
}
pub fn test_classify() {
    assert_eq!(classify(0), "zero");
    assert_eq!(classify(5), "small: 5");
    assert_eq!(classify(-5), "neg small: -5");
    assert_eq!(classify(15), "big: 15");
}
