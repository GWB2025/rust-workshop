//! 01  Make a reusable channel label
//! Complete `label` so that channel `1` and voltage `2.5` give the text `CH1 = 2.500 V`. Keep three decimal places, including trailing zeroes. Allow zero and two-digit channel numbers, and retain a negative sign when present. Return the text to the test with no newline. Leave the supplied first line in place. It gives you two named inputs and promises a `String` in return.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn label(channel: u8, volts: f64) -> String {
    todo!()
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
