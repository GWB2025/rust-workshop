//! 09  Translate the pen position

pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn shift(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifts_both_axes() {
        let mut p = Point { x: 1.0, y: 2.0 };
        p.shift(3.0, -0.5);
        assert_eq!((p.x, p.y), (4.0, 1.5));
    }

    #[test]
    fn can_move_back() {
        let mut p = Point { x: 2.0, y: -4.0 };
        p.shift(-2.0, 4.0);
        assert_eq!((p.x, p.y), (0.0, 0.0));
    }

    #[test]
    fn shifts_accumulate() {
        let mut p = Point { x: 0.0, y: 1.0 };
        p.shift(1.0, 2.0);
        p.shift(2.0, 1.0);
        assert_eq!((p.x, p.y), (3.0, 4.0));
    }
}
