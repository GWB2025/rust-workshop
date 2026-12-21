//! 12  Decode a whole log

use std::num::ParseIntError;

pub fn log_codes(rows: &[&str]) -> Result<Vec<u16>, ParseIntError> {
    let mut codes = Vec::with_capacity(rows.len());
    for row in rows {
        let code = row.trim().parse::<u16>()?;
        codes.push(code);
    }
    Ok(codes)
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
