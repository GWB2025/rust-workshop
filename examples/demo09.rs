struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn radius(&self) -> f64 {
        self.x.hypot(self.y)
    }
}

fn main() {
    let tip = Point::new(3.0, 4.0);
    println!("{} mm", tip.radius());
}
