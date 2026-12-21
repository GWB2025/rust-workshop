//! 08  Extract a unit without copying

pub fn unit(line: &str) -> &str {
    for (offset, symbol) in line.char_indices() {
        if symbol == '=' {
            return line[..offset].trim();
        }
    }
    line.trim()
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
