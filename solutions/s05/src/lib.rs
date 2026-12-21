//! 05  Sum only the high readings

pub fn summary(samples: [u16; 4], limit: u16) -> (u32, usize) {
    let mut sum: u32 = 0;
    let mut count: usize = 0;
    for mv in samples {
        if mv > limit {
            sum += u32::from(mv);
            count += 1;
        }
    }
    (sum, count)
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
