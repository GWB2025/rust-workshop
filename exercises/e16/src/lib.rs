//! 16  Export a rounded tick count
//! A scale emits one tick for each 10 micrometres. Expose a function `ticks` at the crate root that converts an unsigned distance in micrometres to the nearest whole tick. Round halfway cases upwards, so 14 gives 1 and 15 gives 2. Keep the module `scale` private and use a public re-export. Accept the full `u16` range.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

mod scale {
    pub fn ticks(microns: u16) -> u16 {
        todo!()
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
