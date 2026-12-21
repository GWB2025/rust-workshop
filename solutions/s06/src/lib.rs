//! 06  Add a plot file extension

pub fn plot_name(mut base: String) -> String {
    if !base.ends_with(".svg") {
        base.push_str(".svg");
    }
    base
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
