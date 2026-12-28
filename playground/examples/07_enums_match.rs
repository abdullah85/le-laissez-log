use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Empty,
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => PI * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Empty => 0.0,
    }
}

fn main() {
    let shapes = [Shape::Circle(1.0), Shape::Rect { w: 2.0, h: 3.0 }, Shape::Empty];
    for s in &shapes {
        println!("{:.2}", area(s));
    }

    let maybe: Option<i32> = "42".parse().ok();
    match maybe {
        Some(n) if n > 40 => println!("big {n}"),
        Some(n) => println!("{n}"),
        None => println!("not a number"),
    }
    if let Some(n) = maybe {
        println!("got {n}");
    }
}
