//! 04  Classify a monitored channel
//! Write `band` to return a numeric status. When monitoring is disabled, return `0` for every voltage. Otherwise, readings below 2,495 mV give `1`, readings from 2,495 through 2,505 mV inclusive give `2`, and all higher readings give `3`. The input is unsigned. A reading of zero on an enabled channel therefore gives `1`.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn band(mv: u16, enabled: bool) -> u8 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_overrides_voltage() {
        assert_eq!(band(0, false), 0);
        assert_eq!(band(2_500, false), 0);
    }

    #[test]
    fn endpoints_are_inside() {
        assert_eq!(band(2_495, true), 2);
        assert_eq!(band(2_505, true), 2);
    }

    #[test]
    fn just_outside() {
        assert_eq!(band(2_494, true), 1);
        assert_eq!(band(2_506, true), 3);
    }
}
