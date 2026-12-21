//! 07  Read and clear the counter

pub fn reset(counter: &mut u16) -> u16 {
    let old = *counter;
    *counter = 0;
    old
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
