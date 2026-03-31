use std::sync::mpsc;
use std::thread;

fn process_values(values: Vec<i32>) -> Vec<i32> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for value in values {
            tx.send(value * 2).unwrap();
        }
    });
    let result: Vec<i32> = rx.iter().collect();
    result
}

pub fn test_process_values() {
    let values = vec![1, 2, 3, 4, 5];
    let result = process_values(values);
    assert_eq!(result, vec![2, 4, 6, 8, 10]);
}
