//! 22  Sum lengths once each
//! Replace the constant 99 in `total_mm!` for zero or more unsigned 32-bit expressions. An empty invocation returns zero. Allow a trailing comma and evaluate each expression just once, from left to right. Assume the sum fits in `u32`. Keep the export attribute so other crates can use the macro. Try expanding a two-argument call on paper first.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

#[macro_export]
macro_rules! total_mm {
    ($($value:expr),* $(,)?) => {{
        99_u32 // Replace this deliberately wrong answer.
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
