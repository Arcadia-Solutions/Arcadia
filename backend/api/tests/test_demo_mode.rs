use crate::{common, mocks};

use actix_web::{
    http::StatusCode,
    test::{TestRequest, call_service},
};
use arcadia_api::config::Config;
use arcadia_storage::connection_pool::ConnectionPool;
use common::{TestUser, auth_header, create_test_app_with_config, login_as};
use mocks::mock_redis::MockRedisPool;
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("with_test_users"))]
async fn test_reset_database_to_fixtures(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    assert_eq!(
        pool.find_user_with_id(100).await.unwrap().username,
        "user_basic"
    );

    let highest_user_id = pool
        .reset_database_to_fixtures(include_str!(
            "../../storage/migrations/fixtures/fixtures.sql"
        ))
        .await
        .unwrap();
    assert!(highest_user_id >= 100);

    // the pool's connections were closed, the next ones see the fixtures
    assert_eq!(
        pool.find_user_with_id(100).await.unwrap().username,
        "RatioKing"
    );
    pool.find_user_by_username("picolo").await.unwrap();
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_demo_mode_refuses_password_change(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let mut config = arcadia_shared::config::load::<Config>();
    config.api.demo_mode = true;
    let service = create_test_app_with_config(pool, MockRedisPool::default(), config).await;
    let user = login_as(&service, TestUser::Standard).await;

    let req = TestRequest::put()
        .insert_header(auth_header(&user.token))
        .uri("/api/users/password")
        .set_json(serde_json::json!({
            "current_password": "test_password",
            "new_password": "BrandNewPassword123",
            "new_password_verify": "BrandNewPassword123",
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}
