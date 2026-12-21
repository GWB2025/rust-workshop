//! Optional extension. Generate a regular polygon on the triangle's incircle.
use std::f64::consts::TAU;
use std::fs::File;
use std::io::Write;

fn sketch(sides: usize) -> Result<String, String> {
    if !(3..=4096).contains(&sides) {
        return Err("choose between 3 and 4096 sides".to_owned());
    }

    let mut points = Vec::new();
    for index in 0..sides {
        let angle = TAU * index as f64 / sides as f64;
        let x = 30.0 + 10.0 * angle.cos();
        let y = 30.0 + 10.0 * angle.sin();
        points.push(format!("{x},{y}"));
    }
    // Cloning the first string closes the polygon without rounding drift.
    points.push(points[0].clone());
    Ok(format!("20,20 60,20 20,50 20,20\n{}\n", points.join(" ")))
}

fn main() -> Result<(), String> {
    let text = sketch(64)?;
    let name = "my-incircle.txt";
    let mut file = File::create_new(name).map_err(|e| format!("{name}: {e}"))?;
    file.write_all(text.as_bytes()).map_err(|e| format!("{name}: {e}"))?;
    println!("Created {name}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polygon_is_closed_and_has_the_correct_length() {
        let text = sketch(64).unwrap();
        let points: Vec<_> = text.lines().nth(1).unwrap().split_whitespace().collect();
        assert_eq!(points.len(), 65);
        assert_eq!(points[0], "40,30");
        assert_eq!(points[0], points[64]);
        let lengths = plot_mm::parse(&text).unwrap().travel();
        let expected = 120.0 + 1280.0 * (std::f64::consts::PI / 64.0).sin();
        assert!((lengths.down - expected).abs() < 1e-9);
        assert!((lengths.up - 500.0_f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn rejects_too_few_sides() {
        for count in 0..3 {
            assert!(sketch(count).is_err());
        }
    }
}
