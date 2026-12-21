//! 15  Locate a corrupt measurement

pub fn parse_log(text: &str) -> Result<Vec<u16>, usize> {
    let mut values = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let field = line.trim();
        if field.is_empty() || field.starts_with('#') {
            continue;
        }
        let value = field.parse::<u16>().map_err(|_| i + 1)?;
        values.push(value);
    }
    Ok(values)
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
