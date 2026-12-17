use std::time::Duration;

use tokio::time::timeout;

use super::end_signal;

const A_MOMENT: Duration = Duration::from_millis(50);

#[tokio::test]
async fn without_a_signal_it_is_not_ready() {
    let end = end_signal().expect("the system tells about signals");

    assert!(timeout(A_MOMENT, end).await.is_err());
}
