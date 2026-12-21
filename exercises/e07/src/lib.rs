//! 07  Read and clear the counter
//! Write `reset` for a counter of type `u16`. Take a mutable reference, return the previous count and leave the caller’s counter at zero. A count of 41 should yield 41 on the first call and 0 on the next. Clearing a full counter must also work. `u16::MAX` names the largest value the type can hold.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn reset(counter: &mut u16) -> u16 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_old_count() {
        let mut n = 41;
        assert_eq!(reset(&mut n), 41);
    }

    #[test]
    fn clears_original() {
        let mut n = u16::MAX;
        reset(&mut n);
        assert_eq!(n, 0);
    }

    #[test]
    fn next_read_is_zero() {
        let mut n = 7;
        reset(&mut n);
        assert_eq!(reset(&mut n), 0);
    }
}
