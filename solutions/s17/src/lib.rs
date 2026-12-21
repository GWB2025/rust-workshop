//! 17  Compare two kinds of reading

pub trait Reading {
    fn mv(&self) -> u32;
}

pub struct Volts(pub u16);

impl Reading for u16 {
    fn mv(&self) -> u32 {
        u32::from(*self)
    }
}

impl Reading for Volts {
    fn mv(&self) -> u32 {
        u32::from(self.0) * 1_000
    }
}

pub fn above<T: Reading>(input: &T, limit: u32) -> bool {
    input.mv() > limit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_input() {
        assert!(above(&2_501_u16, 2_500));
    }

    #[test]
    fn whole_volts() {
        assert!(!above(&Volts(3), 3_000));
        assert!(above(&Volts(70), 65_535));
    }

    #[test]
    fn another_source() {
        struct Probe;
        impl Reading for Probe {
            fn mv(&self) -> u32 { 400 }
        }
        assert!(!above(&Probe, 401));
    }
}
