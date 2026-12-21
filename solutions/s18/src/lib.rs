//! 18  Choose a caption or a fallback

pub fn caption<'a>(name: &'a str, spare: &'a str) -> &'a str {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        spare.trim()
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_real_label() {
        let name = String::from("  pen A  ");
        assert_eq!(caption(&name, "spare"), "pen A");
    }

    #[test]
    fn uses_fallback_for_blanks() {
        let spare = String::from("  default ");
        assert_eq!(caption(" \t", &spare), "default");
    }

    #[test]
    fn both_blank() {
        assert_eq!(caption("", "   "), "");
    }
}
