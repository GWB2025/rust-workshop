//! 03  Estimate a plotter run
//! Write `run_ms` to return the total duration of a job in milliseconds. The plotter performs a single setup, even when the number of passes is zero. Each pass takes the same time. Three passes of 250 ms with 40 ms of setup should give 790 ms. All three inputs can be any `u16` value. Return a `u32`.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub fn run_ms(passes: u16, pass_ms: u16, setup_ms: u16) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_once() {
        assert_eq!(run_ms(3, 250, 40), 790);
    }

    #[test]
    fn no_passes() {
        assert_eq!(run_ms(0, 250, 40), 40);
    }

    #[test]
    fn long_run() {
        assert_eq!(run_ms(1_000, 100, 5), 100_005);
    }
}
