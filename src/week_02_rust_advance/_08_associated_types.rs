// Implement Add for Vec2
// Implement Display for Vec2 — format as (x, y) with 1 decimal
trait Summary {
    type Output;
    fn summarize(&self) -> Self::Output;
}
struct Numbers {
    data: Vec<i32>,
}
struct Words {
    data: Vec<String>,
}
impl Summary for Numbers {
    type Output = i32;
    fn summarize(&self) -> Self::Output {
        self.data.iter().sum()
    }
}
impl Summary for Words {
    type Output = String;
    fn summarize(&self) -> Self::Output {
        self.data.join(" ")
    }
}
