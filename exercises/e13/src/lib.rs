//! 13  Measure excess above a threshold
//! Write `excess` using an iterator chain. Take a borrowed slice of unsigned 16-bit samples and a limit of the same type. Return a vector containing the amount by which each sample strictly exceeds the limit. Preserve order and repetitions. With limit 10, `[12, 4, 10, 12]` gives `[2, 2]`. Empty input or no exceedances gives an empty vector.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn excess(samples: &[u16], limit: u16) -> Vec<u16> {
    todo!()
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
