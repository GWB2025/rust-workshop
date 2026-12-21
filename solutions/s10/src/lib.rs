//! 10  Accept ten-bit samples

pub enum Sample {
    Missing,
    Raw(u16),
}

pub fn valid(input: Sample) -> Option<u16> {
    match input {
        Sample::Raw(n) if n < 1024 => Some(n),
        Sample::Raw(_) | Sample::Missing => None,
    }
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
