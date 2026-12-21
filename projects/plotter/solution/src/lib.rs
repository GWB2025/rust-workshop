//! Geometry and SVG for an A6 landscape postcard.

pub const WIDTH: f64 = 148.0;
pub const HEIGHT: f64 = 105.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

fn parse_point(token: &str) -> Result<Point, String> {
    let (a, b) = token
        .split_once(',')
        .ok_or_else(|| format!("expected x,y in '{token}'"))?;
    let x = a.parse::<f64>().map_err(|_| format!("bad x in '{token}'"))?;
    let y = b.parse::<f64>().map_err(|_| format!("bad y in '{token}'"))?;

    if !x.is_finite() || !y.is_finite() {
        return Err(format!("non-finite coordinate in '{token}'"));
    }
    if !(0.0..=WIDTH).contains(&x) || !(0.0..=HEIGHT).contains(&y) {
        return Err(format!("point '{token}' outside {WIDTH} x {HEIGHT} mm"));
    }
    Ok(Point { x, y })
}

/// Each stroke contains at least two points. Only the parser builds drawings.
#[derive(Debug)]
pub struct Drawing {
    strokes: Vec<Vec<Point>>,
}

/// Read one stroke per line. Blank lines and whole-line comments are ignored.
pub fn parse(text: &str) -> Result<Drawing, String> {
    let mut strokes = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let number = index + 1;
        let mut stroke = Vec::new();
        for token in line.split_whitespace() {
            let point = parse_point(token).map_err(|e| format!("line {number}: {e}"))?;
            if stroke.last() == Some(&point) {
                return Err(format!("line {number}: repeated adjacent point '{token}'"));
            }
            stroke.push(point);
        }
        if stroke.len() < 2 {
            return Err(format!("line {number}: need at least two points"));
        }
        strokes.push(stroke);
    }
    if strokes.is_empty() {
        return Err("no strokes found".to_owned());
    }
    Ok(Drawing { strokes })
}

/// Straight-line distances in millimetres, excluding homing.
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
        let mut total = Travel::default();
        let mut last_end: Option<Point> = None;

        for stroke in &self.strokes {
            if let Some(end) = last_end {
                total.up += end.distance(stroke[0]);
            }
            for pair in stroke.windows(2) {
                total.down += pair[0].distance(pair[1]);
            }
            last_end = stroke.last().copied();
        }
        total
    }

    pub fn svg(&self) -> String {
        let mut image = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}mm" height="{HEIGHT}mm" viewBox="0 0 {WIDTH} {HEIGHT}">"#
        );
        image.push_str(
            r##"
  <g fill="none" stroke="#133d5a" stroke-width="0.36" stroke-linejoin="round">
"##,
        );
        for stroke in &self.strokes {
            let points: Vec<_> = stroke.iter().map(|p| format!("{},{}", p.x, p.y)).collect();
            image.push_str(&format!("    <polyline points=\"{}\" />\n", points.join(" ")));
        }
        image.push_str("  </g>\n</svg>\n");
        image
    }
}

#[cfg(test)]
mod tests;
