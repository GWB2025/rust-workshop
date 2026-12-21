//! Independent project. Try the brief on page 101 before reading this file.
use std::env;
use std::fs;
use std::io;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_or_comments_only() {
        assert_eq!(summarise("  \n # trial"), Ok(None));
    }

    #[test]
    fn single_sample() {
        assert_eq!(summarise("120"), Ok(Some((1, 120.0, 120.0, 120.0))));
    }

    #[test]
    fn sample_data() {
        let (n, low, high, mean) = summarise(SAMPLE).unwrap().unwrap();
        assert_eq!((n, low, high), (4, 123.8, 125.0));
        assert!((mean - 124.3).abs() < 1e-10);
    }

    #[test]
    fn report_original_line() {
        assert_eq!(summarise(" # skip\n121.3\n\nOPEN\n0"), Err(4));
    }

    #[test]
    fn rejects_invalid_resistance() {
        for text in ["NaN", "inf", "-inf", "0", "-1", "1.2 # note"] {
            assert_eq!(summarise(text), Err(1));
        }
    }

    #[test]
    fn avoids_overflow_in_naive_sum() {
        assert_eq!(
            summarise("1e308\n1e308"),
            Ok(Some((2, 1e308, 1e308, 1e308)))
        );
    }
}

const SAMPLE: &str = include_str!("../data/coils.txt");
type Summary = (usize, f64, f64, f64);

fn summarise(text: &str) -> Result<Option<Summary>, usize> {
    let mut count = 0;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut mean = 0.0;
    for (index, line) in text.lines().enumerate() {
        let token = line.trim();
        if token.is_empty() || token.starts_with('#') {
            continue;
        }
        let x = token.parse::<f64>().map_err(|_| index + 1)?;
        if !x.is_finite() || x <= 0.0 {
            return Err(index + 1);
        }
        count += 1;
        min = min.min(x);
        max = max.max(x);
        mean += (x - mean) / count as f64;
    }
    Ok((count != 0).then_some((count, min, max, mean)))
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let path = args.next();
    if args.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected at most one file",
        ));
    }
    let input = match path {
        Some(p) => fs::read_to_string(p)?,
        None => SAMPLE.to_string(),
    };
    match summarise(&input) {
        Err(n) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid reading on line {n}"),
            ));
        }
        Ok(None) => println!("No readings"),
        Ok(Some((n, lo, hi, mean))) => {
            println!("n={n}  min={lo:.2}  max={hi:.2}  mean={mean:.2} ohm");
        }
    }
    Ok(())
}
