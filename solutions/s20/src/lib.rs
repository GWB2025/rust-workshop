//! 20  Count alarms in two workers

pub fn alarms(
    a: Vec<u16>,
    b: Vec<u16>,
    limit: u16,
) -> (usize, usize) {
    let launch = |log: Vec<u16>| {
        std::thread::spawn(move || {
            log.into_iter().filter(|&x| x > limit).count()
        })
    };
    let first = launch(a);
    let second = launch(b);
    (
        first.join().expect("first worker panicked"),
        second.join().expect("second worker panicked"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_bank_order() {
        let counts = alarms(vec![7, 2, 8], vec![1, 9], 5);
        assert_eq!(counts, (2, 1));
    }

    #[test]
    fn excludes_the_limit() {
        assert_eq!(alarms(vec![5, 5], vec![6, 5], 5), (0, 1));
    }

    #[test]
    fn accepts_empty_banks() {
        assert_eq!(alarms(vec![], vec![1], 0), (0, 1));
        assert_eq!(alarms(vec![], vec![], 0), (0, 0));
    }
}
