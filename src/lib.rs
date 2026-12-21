//! Warm-up. Run cargo test --offline from the workshop directory.

pub fn volts(mv: i32) -> f64 {
    f64::from(mv) / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero() {
        assert_eq!(volts(0), 0.0);
    }

    #[test]
    fn half_a_volt() {
        assert_eq!(volts(500), 0.5);
    }

    #[test]
    fn reversed() {
        assert_eq!(volts(-1250), -1.25);
    }
}
