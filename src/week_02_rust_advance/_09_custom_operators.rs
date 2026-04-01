use std::fmt;
use std::ops::Add;

struct Vec2 {
    x: f64,
    y: f64,
}
impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}
impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.1}, {:.1})", self.x as f64, self.y as f64)
    }
}
// Implement Add for Vec2
// Implement Display for Vec2 — format as (x, y) with 1 decimal

fn add_vecs(a: Vec2, b: Vec2) -> String {
    format!("{}", a + b)
}
pub fn f() {
    println!(
        "{}",
        add_vecs(Vec2 { x: 1.0, y: 2.0 }, Vec2 { x: 3.0, y: 4.0 })
    );
}
