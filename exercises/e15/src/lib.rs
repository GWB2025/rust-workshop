//! 15  Locate a corrupt measurement
//! Write `parse_log` for one unsigned 16-bit integer per line. Trim whitespace. Ignore blank lines and lines whose trimmed text begins with `#`. Reject trailing comments on data lines. Return the readings in order or the first bad physical line number, starting at one. For `"# test\n10\nOFF"`, return `Err(3)`. Empty input succeeds with an empty vector.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn parse_log(text: &str) -> Result<Vec<u16>, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_measurements_and_ignores_notes() {
        let log = "  # trial 1\r\n 42 \r\n\r\n0\n42\n";
        assert_eq!(parse_log(log), Ok(vec![42, 0, 42]));
    }

    #[test]
    fn reports_the_first_bad_physical_line() {
        let log = "# trial 2\n\n10\nOFF\n99999";
        assert_eq!(parse_log(log), Err(4));
        assert_eq!(parse_log("2 # note"), Err(1));
        assert_eq!(parse_log("0\n65536"), Err(2));
    }

    #[test]
    fn accepts_no_measurements() {
        assert_eq!(parse_log(""), Ok(vec![]));
        assert_eq!(parse_log("  \n# none\n"), Ok(vec![]));
    }
}
