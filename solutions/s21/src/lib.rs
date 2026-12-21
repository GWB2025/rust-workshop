//! 21  Read an optional sample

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
    let reply = std::future::ready(input).await;
    reply.map(|mv| f64::from(mv) / 1000.0)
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
