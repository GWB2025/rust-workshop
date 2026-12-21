//! 04  Classify a monitored channel

pub fn band(mv: u16, enabled: bool) -> u8 {
    if enabled {
        match mv {
            0..=2_494 => 1,
            2_495..=2_505 => 2,
            _ => 3,
        }
    } else {
        0
    }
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
