use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::CloseSourcesUseCase;
use crate::core::application::source_service::MockSourceService;
use crate::lib_test::immediate;

#[test]
fn every_source_is_ended_once() {
    let closed = Arc::new(AtomicUsize::new(0));
    let counter = closed.clone();
    let mut sources = MockSourceService::new();
    sources.expect_close().returning(move || {
        counter.fetch_add(1, Ordering::SeqCst);
    });

    immediate(CloseSourcesUseCase::new(Arc::new(sources)).execute());

    assert_eq!(closed.load(Ordering::SeqCst), 1);
}
