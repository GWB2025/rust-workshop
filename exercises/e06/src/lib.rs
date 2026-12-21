//! 06  Add a plot file extension
//! Take ownership of a file name and return an owned `String`. Append `.svg` only if those exact four characters are absent from the end. The comparison is case-sensitive. Thus `coil` becomes `coil.svg`, `coil.svg` stays unchanged and `A.SVG` becomes `A.SVG.svg`. Treat this as a text exercise. There is no need to open or save any files.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn plot_name(mut base: String) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_extension() {
        assert_eq!(plot_name(String::from("coil")), "coil.svg");
    }

    #[test]
    fn keeps_existing_extension() {
        assert_eq!(plot_name(String::from("coil.svg")), "coil.svg");
    }

    #[test]
    fn upper_case_is_different() {
        assert_eq!(plot_name(String::from("A.SVG")), "A.SVG.svg");
    }
}
