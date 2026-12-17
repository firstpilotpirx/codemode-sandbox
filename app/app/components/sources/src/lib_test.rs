//! Runs a future that never waits, for the tests of `core/`, which know no runtime.

use std::{
    pin::pin,
    task::{Context, Poll, Waker},
};

pub(crate) fn immediate<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the future waits for something"),
    }
}

#[test]
fn a_ready_future_gives_its_value() {
    assert_eq!(immediate(async { 7 }), 7);
}
