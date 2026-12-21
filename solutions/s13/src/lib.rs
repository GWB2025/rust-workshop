//! 13  Measure excess above a threshold

pub fn excess(samples: &[u16], limit: u16) -> Vec<u16> {
    samples
        .iter()
        .copied()
        .filter(|&x| x > limit)
        .map(|x| x - limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_excess_in_acquisition_order() {
        let log = vec![12, 4, 14, 12];
        assert_eq!(excess(&log, 10), vec![2, 4, 2]);
        assert_eq!(log, vec![12, 4, 14, 12]);
    }

    #[test]
    fn excludes_the_threshold_itself() {
        assert_eq!(excess(&[0, 9, 10], 10), Vec::<u16>::new());
        assert_eq!(excess(&[0, 65535], 0), vec![65535]);
    }

    #[test]
    fn handles_no_samples() {
        assert!(excess(&[], 8).is_empty());
    }
}
