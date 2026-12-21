//! Geometry and SVG for an A6 landscape postcard.
// Remove this allowance once the last exercise is complete.
#![allow(dead_code)]

pub const WIDTH: f64 = 148.0;
pub const HEIGHT: f64 = 105.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn distance(self, _other: Self) -> f64 {
        todo!("1. Find the length of one segment")
    }
}

fn parse_point(_token: &str) -> Result<Point, String> {
    todo!("2. Check a single x,y pair")
}

#[derive(Debug)]
pub struct Drawing {
    strokes: Vec<Vec<Point>>,
}

pub fn parse(_text: &str) -> Result<Drawing, String> {
    todo!("3. Validate all strokes with physical line numbers")
}

#[derive(Debug, Default)]
pub struct Travel {
    pub down: f64,
    pub up: f64,
}

impl Drawing {
    pub fn count(&self) -> usize {
        self.strokes.len()
    }

    pub fn travel(&self) -> Travel {
        todo!("4. Separate pen-down segments from pen-up moves")
    }

    pub fn svg(&self) -> String {
        todo!("5. Emit an SVG with one polyline per stroke")
    }
}

#[cfg(test)]
mod tests;
