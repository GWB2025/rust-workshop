//! 17  Compare two kinds of reading
//! Implement `Reading` for raw `u16` values expressed in millivolts and for `Volts`, a wrapper containing whole volts. Write `above` once for any source that implements `Reading`. Return true only when its converted value strictly exceeds a `u32` limit in millivolts. Three whole volts equal 3,000 mV. Support values such as 70 V without overflow.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub trait Reading {
    fn mv(&self) -> u32;
}
pub struct Volts(pub u16);
impl Reading for u16 {
    fn mv(&self) -> u32 { todo!() }
}
impl Reading for Volts {
    fn mv(&self) -> u32 { todo!() }
}
pub fn above<T: Reading>(input: &T, limit: u32) -> bool {
    todo!()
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
