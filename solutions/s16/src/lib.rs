//! 16  Export a rounded tick count

mod scale {
    pub fn ticks(microns: u16) -> u16 {
        let whole = microns / 10;
        if microns % 10 >= 5 {
            whole + 1
        } else {
            whole
        }
    }
}

pub use scale::ticks;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_name() {
        assert_eq!(ticks(15), 2);
    }

    #[test]
    fn below_half() {
        assert_eq!(ticks(14), 1);
        assert_eq!(ticks(0), 0);
    }

    #[test]
    fn largest_distance() {
        assert_eq!(ticks(65_535), 6_554);
    }
}
