use crate::common;

use actix_web::http::StatusCode;
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::bonus_points_log::{
    BonusPointsLogOrderByColumn, SearchBonusPointsLogsQuery,
};
use arcadia_storage::models::common::OrderByDirection;
use arcadia_storage::models::conversation::{
    ConversationSearchOrderByColumn, ConversationSearchQuery,
};
use arcadia_storage::models::gift::{Gift, MassGiftResult, UserCreatedGift};
use arcadia_storage::models::user::{SearchUsersQuery, UserSearchFilter, UserSearchOrderBy};
use common::{
    TestUser, auth_header, call_and_read_body_json_with_status, create_test_app_and_login,
};
use serde_json::json;
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("with_test_users", "with_test_gift_balance"))]
async fn test_gift_updates_sender_and_receiver_balances_and_sends_message(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    // Get initial balances
    let sender_before = pool.find_user_with_id(100).await.unwrap();
    let receiver_before = pool.find_user_with_id(101).await.unwrap();

    assert_eq!(sender_before.bonus_points, 1000);
    assert_eq!(sender_before.freeleech_tokens, 10);
    assert_eq!(receiver_before.bonus_points, 500);
    assert_eq!(receiver_before.freeleech_tokens, 5);

    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let gift = UserCreatedGift {
        message: "Test gift".into(),
        receiver_id: 101,
        bonus_points: 100,
        freeleech_tokens: 2,
    };

    let req = test::TestRequest::post()
        .uri("/api/gifts")
        .insert_header(auth_header(&user.token))
        .set_json(&gift)
        .to_request();

    let created_gift: Gift =
        call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    assert_eq!(created_gift.bonus_points, 100);
    assert_eq!(created_gift.freeleech_tokens, 2);
    assert_eq!(created_gift.sender_id, 100);
    assert_eq!(created_gift.receiver_id, 101);

    // Verify sender's balance was decremented
    let sender_after = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(sender_after.bonus_points, 900);
    assert_eq!(sender_after.freeleech_tokens, 8);

    // Verify receiver's balance was incremented
    let receiver_after = pool.find_user_with_id(101).await.unwrap();
    assert_eq!(receiver_after.bonus_points, 600);
    assert_eq!(receiver_after.freeleech_tokens, 7);

    // Verify receiver got a message (from user ID 1)
    let search_query = arcadia_storage::models::conversation::ConversationSearchQuery {
        search_term: None,
        search_titles_only: false,
        page: 1,
        page_size: 50,
        user_id: None,
        order_by_column:
            arcadia_storage::models::conversation::ConversationSearchOrderByColumn::LastMessage,
        order_by_direction: arcadia_storage::models::common::OrderByDirection::Desc,
        all_conversations: false,
    };
    let conversations = pool
        .search_conversations(101, &search_query, false)
        .await
        .unwrap();

    assert!(!conversations.results.is_empty());

    let gift_conversation = conversations
        .results
        .iter()
        .find(|c| c.subject == "You received a gift!")
        .expect("Gift notification conversation not found");

    assert_eq!(gift_conversation.sender_id, 1);
    assert_eq!(gift_conversation.receiver_id, 101);
}

#[sqlx::test(fixtures("with_test_users", "with_test_gift_balance"))]
async fn test_concurrent_gifts_can_not_spend_more_than_the_balance(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let gift = UserCreatedGift {
        message: "Test gift".into(),
        receiver_id: 101,
        bonus_points: 600,
        freeleech_tokens: 0,
    };

    let (first, second) =
        futures::join!(pool.create_gift(&gift, 100), pool.create_gift(&gift, 100));
    assert!(first.is_ok() != second.is_ok());

    let sender_after = pool.find_user_with_id(100).await.unwrap();
    assert_eq!(sender_after.bonus_points, 400);
}

#[sqlx::test(fixtures("with_test_users", "with_test_gift_balance"))]
async fn test_negative_gift_is_refused(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

    let req = test::TestRequest::post()
        .uri("/api/gifts")
        .insert_header(auth_header(&user.token))
        .set_json(UserCreatedGift {
            message: "Test gift".into(),
            receiver_id: 101,
            bonus_points: -100,
            freeleech_tokens: -2,
        })
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let receiver_after = pool.find_user_with_id(101).await.unwrap();
    assert_eq!(receiver_after.bonus_points, 500);
}

fn mass_gift_request(token: &str, bonus_points: i64) -> actix_http::Request {
    test::TestRequest::post()
        .uri("/api/gifts/mass")
        .insert_header(auth_header(token))
        .set_json(json!({
            // alice_smith and alice_wonder
            "username": "alice",
            "hide_banned": true,
            "message": "Happy holidays",
            "bonus_points": bonus_points,
            "freeleech_tokens": 2,
        }))
        .to_request()
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_users_for_search",
    "with_test_gift_balance"
))]
async fn test_mass_gift_is_sent_to_every_matching_user_and_paid_by_the_sender(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, sender) =
        create_test_app_and_login(Arc::clone(&pool), TestUser::SendMassPm).await;
    let balance = async |user_id: i32| {
        let user = pool.find_user_with_id(user_id).await.unwrap();
        (user.bonus_points, user.freeleech_tokens)
    };
    let receiver_before = balance(200).await;

    let result: MassGiftResult = call_and_read_body_json_with_status(
        &service,
        mass_gift_request(&sender.token, 100),
        StatusCode::CREATED,
    )
    .await;
    assert_eq!(result.gifts_sent, 2);

    assert_eq!(balance(167).await, (800, 6));
    for receiver_id in [200, 203] {
        assert_eq!(
            balance(receiver_id).await,
            (receiver_before.0 + 100, receiver_before.1 + 2)
        );
    }

    let logs = async |user_id: i32| {
        let query = SearchBonusPointsLogsQuery {
            page: 1,
            page_size: 10,
            order_by_column: BonusPointsLogOrderByColumn::CreatedAt,
            order_by_direction: OrderByDirection::Asc,
            from_date: "2000-01-01T00:00:00Z".parse().unwrap(),
            to_date: "2999-01-01T00:00:00Z".parse().unwrap(),
            actions: String::new(),
            user_id,
        };
        let mut logs: Vec<(i64, String)> = pool
            .search_bonus_points_logs(&query)
            .await
            .unwrap()
            .results
            .into_iter()
            .map(|log| (log.amount, log.details.unwrap()))
            .collect();
        logs.sort();
        logs
    };
    assert_eq!(
        logs(167).await,
        [
            (-100, "to alice_smith".to_string()),
            (-100, "to alice_wonder".to_string())
        ]
    );
    assert_eq!(logs(200).await, [(100, "from user_mass_pm".to_string())]);

    // one gift is affordable, but not one for each of the two users: none is sent
    let response = test::call_service(&service, mass_gift_request(&sender.token, 500)).await;
    assert!(response.status().is_client_error());
    assert_eq!(balance(167).await, (800, 6));
    assert_eq!(balance(200).await.0, receiver_before.0 + 100);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_users_for_search",
    "with_test_gift_balance"
))]
async fn test_mass_gift_without_permission_is_forbidden(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let response = test::call_service(&service, mass_gift_request(&user.token, 100)).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users", "with_test_gift_balance"))]
async fn test_empty_gifts_are_refused(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::SendMassPm).await;

    for (uri, receivers) in [
        ("/api/gifts", json!({ "receiver_id": 101 })),
        ("/api/gifts/mass", json!({ "hide_banned": false })),
    ] {
        let mut body = json!({ "message": "", "bonus_points": 0, "freeleech_tokens": 0 });
        body.as_object_mut()
            .unwrap()
            .extend(receivers.as_object().unwrap().clone());
        let req = test::TestRequest::post()
            .uri(uri)
            .insert_header(auth_header(&user.token))
            .set_json(body)
            .to_request();
        let response = test::call_service(&service, req).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_gift_balance"))]
async fn test_mass_gift_notifies_the_receivers_and_skips_the_system_user(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, sender) =
        create_test_app_and_login(Arc::clone(&pool), TestUser::SendMassPm).await;

    let req = test::TestRequest::post()
        .uri("/api/gifts/mass")
        .insert_header(auth_header(&sender.token))
        .set_json(json!({
            "hide_banned": false,
            "message": "",
            "bonus_points": 1,
            "freeleech_tokens": 0,
        }))
        .to_request();
    let result: MassGiftResult =
        call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    // everyone but the system user and the sender
    let all_users = pool
        .search_users(&SearchUsersQuery {
            filter: UserSearchFilter {
                username: None,
                registered_after: None,
                registered_before: None,
                permissions: None,
                permissions_match: None,
                hide_banned: false,
            },
            order_by: UserSearchOrderBy::Username,
            order_by_direction: OrderByDirection::Asc,
            page: 1,
            page_size: 1,
        })
        .await
        .unwrap()
        .total_items;
    assert_eq!(result.gifts_sent, all_users - 2);
    assert_eq!(pool.find_user_with_id(1).await.unwrap().bonus_points, 0);

    let conversations = async |user_id: i32| {
        let query = ConversationSearchQuery {
            search_term: Some("has sent you a gift of".to_string()),
            search_titles_only: false,
            page: 1,
            page_size: 10,
            user_id: None,
            order_by_column: ConversationSearchOrderByColumn::CreatedAt,
            order_by_direction: OrderByDirection::Asc,
            all_conversations: false,
        };
        pool.search_conversations(user_id, &query, false)
            .await
            .unwrap()
            .total_items
    };
    assert_eq!(conversations(100).await, 1);
    assert_eq!(conversations(101).await, 1);
    assert_eq!(conversations(167).await, 0);
}
