use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

use super::ClosingReader;

#[tokio::test]
async fn tells_the_end_only_at_the_end() {
    let closed = CancellationToken::new();
    let mut reader = ClosingReader::new(&b"ab"[..], closed.clone());

    let mut read = [0; 2];
    reader.read_exact(&mut read).await.unwrap();
    assert_eq!(&read, b"ab");
    assert!(!closed.is_cancelled(), "there may be more");

    assert_eq!(reader.read(&mut read).await.unwrap(), 0);
    assert!(closed.is_cancelled());
}
