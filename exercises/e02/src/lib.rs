//! 02  Apply a signed correction
//! Complete `volts` for an unsigned millivolt reading and a signed correction, also in millivolts. Add the correction, then return the result in volts as `f64`. A reading of 2,488 with a correction of +12 should give 2.5. Allow negative corrected values and results larger than 65,535 mV. Do not clamp either end of the range.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn volts(raw_mv: u16, correction_mv: i16) -> f64 {
    todo!()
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
