//! 21  Read an optional sample
//! Complete the body of `sample`. Await `std::future::ready(input)` to simulate an immediate reply, then convert any millivolts received into volts. A missing value must remain missing. The helper `observe` polls once, so a pending operation is an error in this exercise. The tests cover a positive reading, a missing reading and a negative reading.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

use std::future::Future;
use std::task::{Context, Poll, Waker};

pub fn observe<T>(job: impl Future<Output = T>) -> T {
    let mut cx = Context::from_waker(Waker::noop());
    match std::pin::pin!(job).poll(&mut cx) {
        Poll::Ready(x) => x,
        Poll::Pending => panic!("expected an immediate reply"),
    }
}

pub async fn sample(input: Option<i32>) -> Option<f64> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first() {
        assert_eq!(observe(sample(Some(2500))), Some(2.5));
    }

    #[test]
    fn absent() {
        assert_eq!(observe(sample(None)), None);
    }

    #[test]
    fn reversed() {
        assert_eq!(observe(sample(Some(-500))), Some(-0.5));
    }
}
