//! 11  Add two timer intervals
//! Implement `total_ms` for two unsigned 16-bit timer fields supplied as text. Trim both fields, returning the first parsing error you encounter. Return the total in milliseconds as a `u32`. For example, `" 12"` and `"30 "` give `Ok(42)`. Two maximum values must sum to 131,070. Reject an empty field, a negative value or a field above 65,535.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

use std::num::ParseIntError;

pub fn total_ms(a: &str, b: &str) -> Result<u32, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_both_fields() {
        assert_eq!(total_ms(" 12", "30 "), Ok(42));
    }

    #[test]
    fn adds_without_wrapping() {
        assert_eq!(total_ms("65535", "65535"), Ok(131_070));
    }

    #[test]
    fn rejects_bad_input_in_either_position() {
        assert!(total_ms("x", "4").is_err());
        assert!(total_ms("4", "65536").is_err());
        assert!(total_ms("4", "-1").is_err());
        assert!(total_ms("", "4").is_err());
    }
}
