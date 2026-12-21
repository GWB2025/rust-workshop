//! 02  Apply a signed correction

pub fn volts(raw_mv: u16, correction_mv: i16) -> f64 {
    let corrected = i32::from(raw_mv) + i32::from(correction_mv);
    f64::from(corrected) / 1_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_fraction() {
        assert_eq!(volts(2_488, 12), 2.5);
    }

    #[test]
    fn crosses_zero() {
        assert_eq!(volts(100, -225), -0.125);
    }

    #[test]
    fn exceeds_raw_range() {
        assert_eq!(volts(65_535, 465), 66.0);
    }
}
