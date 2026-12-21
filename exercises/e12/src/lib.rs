//! 12  Decode a whole log
//! Write `log_codes` to accept a slice of text fields and return a new vector of unsigned 16-bit readings. Trim surrounding spaces and preserve order, zeros and repeated values. The fields `[" 50", "4", "50 "]` yield `Ok(vec![50, 4, 50])`. Empty input succeeds with an empty vector. Reject the whole batch at the first invalid field, including a blank field.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

use std::num::ParseIntError;

pub fn log_codes(rows: &[&str]) -> Result<Vec<u16>, ParseIntError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_order_and_repetitions() {
        let input = [" 50", "4", "50 ", "0"];
        assert_eq!(log_codes(&input), Ok(vec![50, 4, 50, 0]));
    }

    #[test]
    fn accepts_an_empty_log() {
        assert_eq!(log_codes(&[]), Ok(vec![]));
    }

    #[test]
    fn rejects_an_incomplete_log() {
        assert!(log_codes(&["7", "OFF", "2"]).is_err());
        assert!(log_codes(&["70000"]).is_err());
        assert!(log_codes(&[" "]).is_err());
    }
}
