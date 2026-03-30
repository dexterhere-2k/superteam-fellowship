use std::rc::Rc;

pub fn count_owners(n: usize) -> usize {
    let share = Rc::new("hello".to_string());
    let clone: Vec<Rc<String>> = (0..n).map(|_| Rc::clone(&share)).collect();
    Rc::strong_count(&share)
}
