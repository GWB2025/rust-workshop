//! 03  Estimate a plotter run

pub fn run_ms(passes: u16, pass_ms: u16, setup_ms: u16) -> u32 {
    let running = u32::from(passes) * u32::from(pass_ms);
    running + u32::from(setup_ms)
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
