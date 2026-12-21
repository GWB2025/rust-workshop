//! 22  Sum lengths once each

#[macro_export]
macro_rules! total_mm {
    ($($value:expr),* $(,)?) => {{
        0_u32 $( + ($value) )*
    }};
}

#[cfg(test)]
mod tests {

    #[test]
    fn empty() {
        assert_eq!(total_mm!(), 0_u32);
    }

    #[test]
    fn expressions_and_trailing_comma() {
        let x = 5_u32;
        assert_eq!(total_mm!(x, 2 * x, 1,), 16_u32);
    }

    #[test]
    fn evaluates_once() {
        let mut calls = 0_u32;
        let result = total_mm!({ calls += 1; calls }, 3);
        assert_eq!((result, calls), (4_u32, 1_u32));
    }
}
