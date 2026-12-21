//! 10  Accept ten-bit samples
//! An acquisition board sends either `Sample::Missing` or a raw code stored in a `u16`. A ten-bit reading has 1,024 possible codes, from 0 through 1,023 inclusive. Return `Some(code)` for a valid sample, including zero. Return `None` for missing data and for every larger code. Preserve the accepted code exactly. For example, code 17 should yield `Some(17)`.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub enum Sample {
    Missing,
    Raw(u16),
}

pub fn valid(input: Sample) -> Option<u16> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_endpoints_are_valid() {
        assert_eq!(valid(Sample::Raw(0)), Some(0));
        assert_eq!(valid(Sample::Raw(1023)), Some(1023));
    }

    #[test]
    fn above_ten_bits_is_rejected() {
        assert_eq!(valid(Sample::Raw(1024)), None);
        assert_eq!(valid(Sample::Raw(u16::MAX)), None);
    }

    #[test]
    fn absent_sample_stays_absent() {
        assert_eq!(valid(Sample::Missing), None);
    }
}
