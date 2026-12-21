//! 05  Sum only the high readings
//! Write `summary` for exactly four `u16` readings and a limit. Return a pair containing the sum of the readings strictly above the limit and the number of those readings. For `[1, 2, 3, 4]` with limit `2`, return `(7, 2)`. If none qualify, return `(0, 0)`. Make room for four maximum readings.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn summary(samples: [u16; 4], limit: u16) -> (u32, usize) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_limit_is_excluded() {
        assert_eq!(summary([1, 2, 3, 4], 2), (7, 2));
    }

    #[test]
    fn none_above() {
        assert_eq!(summary([0, 8, 8, 2], 8), (0, 0));
    }

    #[test]
    fn all_above() {
        assert_eq!(summary([65_535; 4], 1), (262_140, 4));
    }
}
