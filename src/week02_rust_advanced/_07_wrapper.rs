use std::fmt::{Display, Formatter, Result};

struct CommaSeparated(Vec<i32>);

// Implement Display for CommaSeparated
impl Display for CommaSeparated {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(
            f,
            "{}",
            self.0
                .iter()
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}
fn format_list(nums: Vec<i32>) -> String {
    CommaSeparated(nums).to_string()
}

pub fn finish() {
    // let w = CommaSeparated(vec![1, 2, 3]);
    println!("{}", format_list(vec![1, 2, 3]))
}
