//! 20  Count alarms in two workers
//! Accept two owned vectors of unsigned 16-bit readings and a common limit. Start one worker per bank. Have each return the count strictly above the limit, using the handle to retrieve its answer. Return both counts in input order. With banks `[7, 2, 8]` and `[1, 9]` and limit 5, return `(2, 1)`. Empty banks contribute zero.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn alarms(
    a: Vec<u16>,
    b: Vec<u16>,
    limit: u16,
) -> (usize, usize) {
    todo!()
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
