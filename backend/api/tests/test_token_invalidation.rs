use std::{sync::Arc, time::Duration};

use actix_http::Request;
use actix_web::{
    Error,
    dev::{Service, ServiceResponse},
    http::StatusCode,
    test::{TestRequest, call_service},
};
use arcadia_storage::connection_pool::ConnectionPool;
use sqlx::PgPool;

use crate::common::{TestUser, auth_header, create_test_app, create_test_app_and_login, login_as};
use crate::mocks::mock_redis::MockRedisPool;

async fn me_status<S>(service: &S, token: &str) -> StatusCode
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let req = TestRequest::get()
        .uri("/api/users/me")
        .insert_header(auth_header(token))
        .to_request();
    call_service(service, req).await.status()
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_reject_invalidated_tokens(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(
        Arc::clone(&pool),
        MockRedisPool::default(),
        TestUser::Standard,
    )
    .await;
    assert_eq!(me_status(&service, &user.token).await, StatusCode::OK);

    let req = TestRequest::post()
        .uri("/api/auth/logout")
        .insert_header(auth_header(&user.token))
        .to_request();
    assert_eq!(call_service(&service, req).await.status(), StatusCode::OK);

    // the token issue date has a precision of one second, a token issued in the same second as
    // the invalidation is rejected
    tokio::time::sleep(Duration::from_secs(1)).await;
    let new_user = login_as(&service, TestUser::Standard).await;

    assert_eq!(
        me_status(&service, &user.token).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(me_status(&service, &new_user.token).await, StatusCode::OK);

    // the invalidation is saved, it survives a restart
    let restarted_service = create_test_app(pool, MockRedisPool::default()).await;
    assert_eq!(
        me_status(&restarted_service, &user.token).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        me_status(&restarted_service, &new_user.token).await,
        StatusCode::OK
    );
}
