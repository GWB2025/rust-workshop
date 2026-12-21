use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Waker};

async fn read() -> u16 {
    println!("inside read");
    let mv = ready(1250_u16).await;
    mv + 1
}

fn main() {
    let mut job = pin!(read());
    println!("before polling");
    let mut cx = Context::from_waker(Waker::noop());
    let result = job.as_mut().poll(&mut cx);
    println!("{result:?}");
}
