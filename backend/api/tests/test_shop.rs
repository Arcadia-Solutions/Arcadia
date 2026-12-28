use crate::common;

use actix_web::http::StatusCode;
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::shop::{BuyFreeleechTokensRequest, BuyUploadRequest, ShopPricing};
use common::{TestUser, auth_header, call_and_read_body_json, create_test_app_and_login};
use sqlx::PgPool;
use std::sync::Arc;

const BYTES_PER_GB: i64 = 1_073_741_824;

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance"))]
async fn test_get_shop_pricing_no_promotion(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/shop/pricing")
        .insert_header(auth_header(&user.token))
        .to_request();

    let pricing: ShopPricing = call_and_read_body_json(&service, req).await;

    assert_eq!(pricing.upload_base_price_per_gb, Some(100));
    assert_eq!(pricing.freeleech_token_base_price, Some(500));
    assert!(!pricing.upload_discount_tiers.as_ref().unwrap().is_empty());
    assert!(
        !pricing
            .freeleech_token_discount_tiers
            .as_ref()
            .unwrap()
            .is_empty()
    );
    // No next class available for newbie in default config
    assert!(pricing.promotion.is_none());
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance", "with_buyable_promotion"))]
async fn test_get_shop_pricing_with_promotion(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let req = test::TestRequest::get()
        .uri("/api/shop/pricing")
        .insert_header(auth_header(&user.token))
        .to_request();

    let pricing: ShopPricing = call_and_read_body_json(&service, req).await;

    let promotion = pricing.promotion.expect("promotion should be available");
    assert_eq!(promotion.next_class_name, "member");
    assert_eq!(promotion.cost, 5000);
    // User has 10000 BP so requirements_met depends on class requirements (none set)
    assert!(promotion.requirements_met);
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance"))]
async fn test_buy_upload_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    let user_before = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user_before.bonus_points, 10000);
    assert_eq!(user_before.uploaded, 0);

    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let request = BuyUploadRequest {
        bytes: 5 * BYTES_PER_GB,
    };

    let req = test::TestRequest::post()
        .uri("/api/shop/buy-upload")
        .insert_header(auth_header(&user.token))
        .set_json(&request)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let user_after = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user_after.bonus_points, 9500);
    assert_eq!(user_after.uploaded, 5 * BYTES_PER_GB);
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance"))]
async fn test_buy_upload_with_discount(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    // Buy 10GB to get 10% discount (threshold is 10GB)
    let request = BuyUploadRequest {
        bytes: 10 * BYTES_PER_GB,
    };

    let req = test::TestRequest::post()
        .uri("/api/shop/buy-upload")
        .insert_header(auth_header(&user.token))
        .set_json(&request)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Base: 10GB * 100 = 1000, with 10% discount = 900
    let user_after = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user_after.bonus_points, 10000 - 900);
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance"))]
async fn test_buy_upload_insufficient_points(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    // Try to buy 200GB (costs 14000 BP with 30% discount, user has 10000)
    let request = BuyUploadRequest {
        bytes: 200 * BYTES_PER_GB,
    };

    let req = test::TestRequest::post()
        .uri("/api/shop/buy-upload")
        .insert_header(auth_header(&user.token))
        .set_json(&request)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance"))]
async fn test_buy_freeleech_tokens_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    let user_before = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user_before.freeleech_tokens, 0);

    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let request = BuyFreeleechTokensRequest { quantity: 3 };

    let req = test::TestRequest::post()
        .uri("/api/shop/buy-freeleech-tokens")
        .insert_header(auth_header(&user.token))
        .set_json(&request)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let user_after = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user_after.freeleech_tokens, 3);
    assert_eq!(user_after.bonus_points, 8500);
}

async fn buy_promotion(pool: Arc<ConnectionPool>) -> StatusCode {
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;
    let req = test::TestRequest::post()
        .uri("/api/shop/buy-promotion")
        .insert_header(auth_header(&user.token))
        .to_request();
    test::call_service(&service, req).await.status()
}

// The promotion must be refused without touching the balance or the class.
async fn assert_promotion_refused(pool: PgPool, expected_status: StatusCode) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    assert_eq!(buy_promotion(Arc::clone(&pool)).await, expected_status);
    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user.bonus_points, 10000);
    assert_eq!(user.class_name, "newbie");
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance", "with_buyable_promotion"))]
async fn test_buy_promotion_success(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    assert_eq!(buy_promotion(Arc::clone(&pool)).await, StatusCode::OK);

    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user.bonus_points, 5000);
    assert_eq!(user.class_name, "member");

    // there is no class above member
    assert_eq!(
        buy_promotion(Arc::clone(&pool)).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        pool.find_user_with_id(100).await.unwrap().bonus_points,
        5000
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance", "with_buyable_promotion"))]
async fn test_concurrent_promotion_purchases_are_charged_once(pool: PgPool) {
    let db = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    let (first, second) = futures::join!(
        pool.purchase_promotion(100, "member", 5000),
        pool.purchase_promotion(100, "member", 5000)
    );
    let charges: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bonus_points_logs
         WHERE user_id = 100 AND action = 'shop_purchase_promotion'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(charges, 1);
    use arcadia_common::error::Error::PromotionNotAvailable;
    assert!(matches!(
        (first, second),
        (Ok(()), Err(PromotionNotAvailable(_))) | (Err(PromotionNotAvailable(_)), Ok(()))
    ));

    let user = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(user.bonus_points, 5000);
    assert_eq!(user.class_name, "member");
}

#[sqlx::test(fixtures("with_test_users", "with_hierarchy_user_classes"))]
async fn test_promotion_during_a_permission_edit_rolls_back_and_can_be_retried(db: PgPool) {
    use arcadia_common::error::Error::PromotionNotAvailable;
    use arcadia_storage::models::user::UserPermission;

    let pool = ConnectionPool::with_pg_pool(db.clone());
    sqlx::query("UPDATE users SET bonus_points = 100 WHERE id = 1000")
        .execute(&db)
        .await
        .unwrap();
    let mut edit = db.begin().await.unwrap();
    sqlx::query("UPDATE user_classes SET new_permissions = '{}' WHERE name = 'advanced_class'")
        .execute(&mut *edit)
        .await
        .unwrap();

    let result = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        pool.purchase_promotion(1000, "advanced_class", 50),
    )
    .await
    .expect("a purchase holding the buyer lock must not wait for a class edit");
    assert!(matches!(result, Err(PromotionNotAvailable(_))));
    edit.commit().await.unwrap();

    let user = pool.find_user_with_id(1000).await.unwrap();
    assert_eq!(user.class_name, "basic_class");
    assert_eq!(user.bonus_points, 100);

    pool.purchase_promotion(1000, "advanced_class", 50)
        .await
        .unwrap();
    let user = pool.find_user_with_id(1000).await.unwrap();
    assert_eq!(user.class_name, "advanced_class");
    assert_eq!(user.bonus_points, 50);
    assert!(!user.permissions.contains(&UserPermission::UploadTorrent));
}

#[sqlx::test(fixtures("with_test_users", "with_test_shop_balance"))]
async fn test_buy_promotion_without_next_class(pool: PgPool) {
    assert_promotion_refused(pool, StatusCode::BAD_REQUEST).await;
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_shop_balance",
    "with_buyable_promotion",
    "with_promotion_shop_item_disabled"
))]
async fn test_buy_promotion_when_shop_item_disabled(pool: PgPool) {
    assert_promotion_refused(pool, StatusCode::FORBIDDEN).await;
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_shop_balance",
    "with_buyable_promotion",
    "with_class_locked_test_user"
))]
async fn test_buy_promotion_with_locked_class(pool: PgPool) {
    assert_promotion_refused(pool, StatusCode::FORBIDDEN).await;
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_shop_balance",
    "with_buyable_promotion",
    "with_unbuyable_promotion"
))]
async fn test_buy_promotion_with_zero_cost_class(pool: PgPool) {
    // a cost of 0 means the class cannot be bought, not that it is free
    assert_promotion_refused(pool, StatusCode::BAD_REQUEST).await;
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_shop_balance",
    "with_buyable_promotion",
    "with_warned_test_user"
))]
async fn test_buy_promotion_while_warned(pool: PgPool) {
    assert_promotion_refused(pool, StatusCode::BAD_REQUEST).await;
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_shop_balance",
    "with_buyable_promotion",
    "with_warned_test_user",
    "with_promotion_allowed_while_warned"
))]
async fn test_buy_promotion_while_warned_when_class_allows_it(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    assert_eq!(buy_promotion(Arc::clone(&pool)).await, StatusCode::OK);
    assert_eq!(
        pool.find_user_with_id(100).await.unwrap().class_name,
        "member"
    );
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_shop_balance",
    "with_buyable_promotion",
    "with_promotion_requiring_upload"
))]
async fn test_buy_promotion_without_meeting_requirements(pool: PgPool) {
    assert_promotion_refused(pool, StatusCode::BAD_REQUEST).await;
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_shop_balance",
    "with_buyable_promotion",
    "with_unaffordable_promotion"
))]
async fn test_buy_promotion_without_enough_bonus_points(pool: PgPool) {
    assert_promotion_refused(pool, StatusCode::CONFLICT).await;
}
