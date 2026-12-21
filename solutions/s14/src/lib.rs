//! 14  Count alarms per channel

use std::collections::HashMap;

pub fn alarm_counts(
    rows: &[(u8, u16)],
    limit: u16,
) -> HashMap<u8, usize> {
    let mut counts = HashMap::new();
    for &(channel, reading) in rows {
        if reading > limit {
            *counts.entry(channel).or_insert(0) += 1;
        }
    }
    counts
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
