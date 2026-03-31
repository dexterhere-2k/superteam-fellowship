struct SafeArray {
    data: Vec<i32>,
}

impl SafeArray {
    fn new(data: Vec<i32>) -> Self {
        SafeArray { data }
    }

    fn get(&self, i: usize) -> Option<i32> {
        if i < self.data.len() {
            Some(self.data[i])
        } else {
            None
        }
    }

    unsafe fn get_unchecked(&self, i: usize) -> i32 {
        self.data[i]
    }

    fn sum_all(&self) -> i32 {
        let mut sum = 0;
        for i in 0..self.data.len() {
            sum += unsafe { self.get_unchecked(i) };
        }
        sum
    }
}

pub fn test_safe_array() {
    let safe_array = SafeArray::new(vec![1, 2, 3, 4, 5]);
    assert_eq!(safe_array.get(0), Some(1));
    assert_eq!(unsafe { safe_array.get_unchecked(0) }, 1);
    assert_eq!(safe_array.sum_all(), 15);
}
