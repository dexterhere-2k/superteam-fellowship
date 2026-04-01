use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn cached_squares(inputs: Vec<i32>) -> Vec<i32> {
    let cache = Arc::new(Mutex::new(HashMap::new()));

    let handl: Vec<_> = inputs
        .iter()
        .map(|&x| {
            let cache = Arc::clone(&cache);
            thread::spawn(move || {
                cache.lock().unwrap().entry(x).or_insert(x * x);
            })
        })
        .collect();

    for h in handl {
        h.join().unwrap();
    }

    let g = cache.lock().unwrap();
    inputs.iter().map(|x| *g.get(x).unwrap()).collect()
}

pub fn test_cached_squares() {
    let inputs = vec![1, 2, 3, 4, 5];
    let expected = vec![1, 4, 9, 16, 25];
    assert_eq!(cached_squares(inputs), expected);
}
