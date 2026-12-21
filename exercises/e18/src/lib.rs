//! 18  Choose a caption or a fallback
//! Return a borrowed caption from two input slices. Trim the proposed caption. If any text remains, return that trimmed view. Otherwise return the trimmed fallback. For example, a proposed value of `  pen A  ` yields `pen A`. Two blank inputs yield an empty slice. Support dynamically allocated strings without creating a new `String`.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn caption<'a>(name: &'a str, spare: &'a str) -> &'a str {
    todo!()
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
