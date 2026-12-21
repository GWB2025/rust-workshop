//! 08  Extract a unit without copying
//! Write `unit` to borrow the text before the first equals sign. Remove surrounding whitespace from that part. If the line has no equals sign, return the whole trimmed line. For ` µA = 45 ` the result is `µA`. A leading equals sign, as in `=5=6`, means an empty unit. The returned slice must refer to the caller’s text.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn unit(line: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_complete_unicode() {
        let line = String::from(" µA = 45 ");
        assert_eq!(unit(&line), "µA");
    }

    #[test]
    fn missing_separator() {
        assert_eq!(unit("  mV "), "mV");
    }

    #[test]
    fn stops_at_first_separator() {
        assert_eq!(unit("=5=6"), "");
    }
}
