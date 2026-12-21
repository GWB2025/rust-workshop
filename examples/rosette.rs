//! Generate one continuous stroke for the plotter project.
use std::f64::consts::TAU;
use std::fs::File;
use std::io::{self, Write};

const STEPS: usize = 4920;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closes_exactly() {
        assert_eq!(point(0), (118.0, 52.5));
        assert_eq!(point(0), point(STEPS));
    }

    #[test]
    fn fits_a_postcard() {
        for i in 0..=STEPS {
            let (x, y) = point(i);
            assert!((8.0..=140.0).contains(&x));
            assert!((8.0..=97.0).contains(&y));
        }
    }

    #[test]
    fn no_repeated_neighbours_at_export_precision() {
        let mut previous = String::new();
        for i in 0..=STEPS {
            let text = pair(i);
            assert_ne!(previous, text);
            previous = text;
        }
    }
}

fn point(i: usize) -> (f64, f64) {
    // The remainder makes the final point identical to the first.
    let t = TAU * (i % STEPS) as f64 / STEPS as f64;
    let (s, c) = (17.0 * t).sin_cos();
    let (u, v) = (24.0 * t).sin_cos();
    (74.0 + 28.0 * c + 16.0 * v, 52.5 + 28.0 * s - 16.0 * u)
}

fn pair(i: usize) -> String {
    let (x, y) = point(i);
    format!("{x:.4},{y:.4}")
}

fn main() -> io::Result<()> {
    let filename = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| "rosette.txt".into());
    let stroke: Vec<String> = (0..=STEPS).map(pair).collect();
    let mut file = File::create_new(&filename)?;
    writeln!(file, "{}", stroke.join(" "))?;
    println!("Wrote {} points to {filename:?}", stroke.len());
    Ok(())
}
