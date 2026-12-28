#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y } // a constructor is a plain function
    }

    fn dist(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    fn shift(&mut self, dx: f64) {
        self.x += dx;
    }
}

fn main() {
    let mut p = Point::new(3.0, 4.0);
    println!("{}", p.dist()); // 5
    p.shift(1.0);
    println!("{p:?}"); // Point { x: 4.0, y: 4.0 }
}
