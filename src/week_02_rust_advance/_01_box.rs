enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn list_sum(list: &List) -> i32 {
    // Recursively sum all values in the list
    let sum = match list {
        List::Cons(value, next) => value + list_sum(next),
        List::Nil => 0,
    };
    sum
}

pub fn test_box() {
    let list = List::Cons(
        1,
        Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
    );
    assert_eq!(list_sum(&list), 6);
}
