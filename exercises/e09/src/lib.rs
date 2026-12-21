//! 09  Translate the pen position
//! Complete `Point::shift` so that it adds signed displacements `dx` and `dy` in millimetres to the existing coordinates. Moving from `(1, 2)` by `(3, -0.5)` should leave the point at `(4, 1.5)`. Update the caller’s point in place. Allow negative coordinates and repeated movements. A displacement that exactly cancels both coordinates should reach the origin.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn shift(&mut self, dx: f64, dy: f64) {
        todo!()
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
