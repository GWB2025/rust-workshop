//! 01  Make a reusable channel label

pub fn label(channel: u8, volts: f64) -> String {
    format!("CH{channel} = {volts:.3} V")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trailing_zeroes() {
        assert_eq!(label(1, 2.5), "CH1 = 2.500 V");
    }

    #[test]
    fn two_digit_channel() {
        assert_eq!(label(12, 0.0), "CH12 = 0.000 V");
    }

    #[test]
    fn negative_rounded() {
        assert_eq!(label(0, -0.1256), "CH0 = -0.126 V");
    }
}
