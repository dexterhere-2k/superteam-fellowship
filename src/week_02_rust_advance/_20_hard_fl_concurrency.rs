use std::thread;

fn parallel_sum(nums: Vec<i32>) -> i32 {
    // Split, spawn two threads, join, return total
    let mid = nums.len() / 2;
    let (l, r) = nums.split_at(mid);
    thread::scope(|s| {
        let h1 = s.spawn(|| l.iter().sum::<i32>());
        let h2 = s.spawn(|| r.iter().sum::<i32>());
        h1.join().unwrap() + h2.join().unwrap()
    })
}
pub fn test_parallel_sum() {
    println!(
        "parallel_sum([1, 2, 3, 4, 5]) = {}",
        parallel_sum(vec![1, 2, 3, 4, 5])
    );
}
