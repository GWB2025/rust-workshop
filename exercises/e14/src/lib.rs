//! 14  Count alarms per channel
//! Write `alarm_counts` for a slice of `(channel, reading)` pairs. Count each reading strictly above the supplied limit, grouped by its `u8` channel. Return a map with `usize` counts. Omit channels that never exceed the limit. For `[(2,11), (1,10), (2,15)]` and limit 10, only channel 2 appears, with count 2. An empty log yields an empty map.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

use std::collections::HashMap;

pub fn alarm_counts(
    rows: &[(u8, u16)],
    limit: u16,
) -> HashMap<u8, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_high_readings_by_channel() {
        let rows = [(2, 11), (1, 30), (2, 15), (1, 9)];
        let expected = HashMap::from([(1, 1), (2, 2)]);
        assert_eq!(alarm_counts(&rows, 10), expected);
    }

    #[test]
    fn omits_channels_with_no_alarms() {
        let rows = [(4, 10), (7, 11), (4, 2)];
        let actual = alarm_counts(&rows, 10);
        assert_eq!(actual.get(&4), None);
        assert_eq!(actual.get(&7), Some(&1));
    }

    #[test]
    fn handles_an_empty_log() {
        assert!(alarm_counts(&[], 10).is_empty());
    }
}
