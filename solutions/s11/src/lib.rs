//! 11  Add two timer intervals

use std::num::ParseIntError;

pub fn total_ms(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let left = a.trim().parse::<u16>()?;
    let right = b.trim().parse::<u16>()?;
    Ok(u32::from(left) + u32::from(right))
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
