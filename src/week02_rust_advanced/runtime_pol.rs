use std::f64::consts::PI;

trait Shape {
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}
struct Rect {
    w: f64,
    h: f64,
}
impl Shape for Circle {
    fn area(&self) -> f64 {
        self.radius * self.radius * PI
    }
}
impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
}
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let sum = shapes.iter().map(|i| i.area()).sum();
    sum
}

pub fn done() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 2.0 }),
        Box::new(Rect { w: 3.0, h: 4.0 }),
        Box::new(Circle { radius: 10.0 }),
    ];
    println!("{}", total_area(&shapes));
}
