use std::sync::{Arc, Mutex};
use std::thread;

fn concurrent_counter(n: usize) -> i32 {
    let a = Arc::new(Mutex::new(0));
    let mut h = Vec::new();
    for _ in 0..n {
        let ab = Arc::clone(&a);
        let handle = thread::spawn(move || {
            let mut counter = ab.lock().unwrap();
            *counter += 1;
        });
        h.push(handle);
    }
    for handle in h {
        handle.join().unwrap();
    }
    let counter = a.lock().unwrap();
    *counter
}

pub fn test_concurrent_counter() {
    concurrent_counter(10);
}
