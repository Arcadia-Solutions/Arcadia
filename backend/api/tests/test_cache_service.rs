use arcadia_api::services::cache_service::CachedSection;
use std::time::Duration;
use tokio::sync::oneshot;

const CACHE_DURATION: Duration = Duration::from_secs(300);

#[tokio::test]
async fn test_concurrent_requests_run_the_query_once() {
    let section = CachedSection::default();

    let (first, second) = tokio::join!(
        section.find_or_rebuild(CACHE_DURATION, async {
            tokio::task::yield_now().await;
            Ok(1)
        }),
        section.find_or_rebuild(CACHE_DURATION, async { panic!("the query ran twice") }),
    );

    assert_eq!((*first.unwrap(), *second.unwrap()), (1, 1));
}

#[tokio::test]
async fn test_expired_value_is_returned_during_its_rebuild() {
    let section = CachedSection::default();
    section
        .find_or_rebuild(Duration::ZERO, async { Ok(1) })
        .await
        .unwrap();

    let (finish_rebuild, rebuild_finished) = oneshot::channel();
    let (rebuilt, expired) = tokio::join!(
        section.find_or_rebuild(Duration::ZERO, async {
            rebuild_finished.await.unwrap();
            Ok(2)
        }),
        async {
            let expired = section
                .find_or_rebuild(Duration::ZERO, async { panic!("the query ran twice") })
                .await;
            finish_rebuild.send(()).unwrap();
            expired
        },
    );

    assert_eq!((*rebuilt.unwrap(), *expired.unwrap()), (2, 1));
}

#[tokio::test]
async fn test_value_invalidated_during_its_rebuild_is_not_cached() {
    let section = CachedSection::default();
    section
        .find_or_rebuild(CACHE_DURATION, async {
            section.invalidate();
            Ok(1)
        })
        .await
        .unwrap();

    let value = section
        .find_or_rebuild(CACHE_DURATION, async { Ok(2) })
        .await;

    assert_eq!(*value.unwrap(), 2);
}
