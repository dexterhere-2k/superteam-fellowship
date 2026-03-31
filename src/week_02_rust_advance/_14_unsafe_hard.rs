fn swap_values(a: &mut i32, b: &mut i32) {
    // Convert to raw pointers, then swap in unsafe block
    let temp = unsafe { *a };
    unsafe {
        *a = *b;
    }
    unsafe {
        *b = temp;
    }
}
pub fn test_swap() {
    let mut a = 5;
    let mut b = 10;
    swap_values(&mut a, &mut b);
    assert_eq!(a, 10);
    assert_eq!(b, 5);
}
