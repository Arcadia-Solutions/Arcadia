use crate::common;

use actix_http::Request;
use actix_web::Error;
use actix_web::dev::{Service, ServiceResponse};
use actix_web::http::StatusCode;
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::common::PaginatedResults;
use arcadia_storage::models::conversation::{
    ConversationHierarchy, ConversationSearchResult, DeleteConversationsForm,
    UpdateConversationsReadStatusForm, UserCreatedConversationMessage,
};
use arcadia_storage::models::notification::NotificationCounts;
use chrono::{DateTime, TimeZone, Utc};
use common::{TestUser, auth_header, call_and_read_body_json, create_test_app_and_login, login_as};
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_cannot_send_message_to_locked_conversation(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let message = UserCreatedConversationMessage {
        conversation_id: 100,
        content: "This should fail".into(),
    };

    let req = test::TestRequest::post()
        .uri("/api/conversations/messages")
        .insert_header(auth_header(&user.token))
        .set_json(&message)
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_third_party_cannot_send_message_to_conversation(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, third_party) = create_test_app_and_login(pool, TestUser::EditSeries).await;

    let req = test::TestRequest::post()
        .uri("/api/conversations/messages")
        .insert_header(auth_header(&third_party.token))
        .set_json(UserCreatedConversationMessage {
            conversation_id: 101,
            content: "injected".into(),
        })
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert!(!resp.status().is_success());
}

const FIXTURE_LAST_SEEN_AT: &str = "2020-01-01T00:00:00Z";

async fn read_conversation<S>(
    service: &S,
    token: &str,
    conversation_id: i64,
) -> ConversationHierarchy
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let req = test::TestRequest::get()
        .uri(&format!("/api/conversations?id={conversation_id}"))
        .insert_header(auth_header(token))
        .to_request();
    call_and_read_body_json(service, req).await
}

fn fixture_anchor() -> DateTime<Utc> {
    FIXTURE_LAST_SEEN_AT.parse().unwrap()
}

/// Any timestamp produced by NOW() during the test must be far above this.
fn just_now_threshold() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap()
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_sender_reading_conversation_marks_only_sender_as_read(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, sender) = create_test_app_and_login(pool, TestUser::Standard).await;
    let observer = login_as(&service, TestUser::ReadAllConversationsThirdParty).await;

    let _ = read_conversation(&service, &sender.token, 101).await;

    let after = read_conversation(&service, &observer.token, 101).await;
    assert!(
        after.sender_last_seen_at > just_now_threshold(),
        "sender_last_seen_at should have been bumped to NOW()"
    );
    assert!(
        after.receiver_last_seen_at.is_none(),
        "receiver_last_seen_at should remain untouched"
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_receiver_reading_conversation_marks_only_receiver_as_read(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, receiver) = create_test_app_and_login(pool, TestUser::EditArtist).await;
    let observer = login_as(&service, TestUser::ReadAllConversationsThirdParty).await;

    let _ = read_conversation(&service, &receiver.token, 101).await;

    let after = read_conversation(&service, &observer.token, 101).await;
    assert_eq!(
        after.sender_last_seen_at,
        fixture_anchor(),
        "sender_last_seen_at should remain untouched"
    );
    let receiver_seen = after
        .receiver_last_seen_at
        .expect("receiver_last_seen_at should have been set");
    assert!(
        receiver_seen > just_now_threshold(),
        "receiver_last_seen_at should have been bumped to NOW()"
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_third_party_without_permission_cannot_read_conversation(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, third_party) = create_test_app_and_login(pool, TestUser::EditSeries).await;
    let observer = login_as(&service, TestUser::ReadAllConversationsThirdParty).await;

    let req = test::TestRequest::get()
        .uri("/api/conversations?id=101")
        .insert_header(auth_header(&third_party.token))
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert!(
        !resp.status().is_success(),
        "non-member without read_all should not be able to read the conversation"
    );

    let after = read_conversation(&service, &observer.token, 101).await;
    assert_eq!(after.sender_last_seen_at, fixture_anchor());
    assert!(after.receiver_last_seen_at.is_none());
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_third_party_with_read_all_permission_does_not_change_read_status(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, observer) =
        create_test_app_and_login(pool, TestUser::ReadAllConversationsThirdParty).await;

    let response = read_conversation(&service, &observer.token, 101).await;
    assert_eq!(response.sender_last_seen_at, fixture_anchor());
    assert!(response.receiver_last_seen_at.is_none());

    let after = read_conversation(&service, &observer.token, 101).await;
    assert_eq!(after.sender_last_seen_at, fixture_anchor());
    assert!(after.receiver_last_seen_at.is_none());
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_conversation_member_reading_conversation_and_read_all_permission_still_marks_as_read(
    pool: PgPool,
) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, member) =
        create_test_app_and_login(pool, TestUser::ReadAllConversationsMember).await;
    let observer = login_as(&service, TestUser::ReadAllConversationsThirdParty).await;

    let _ = read_conversation(&service, &member.token, 102).await;

    let after = read_conversation(&service, &observer.token, 102).await;
    assert!(
        after.sender_last_seen_at > just_now_threshold(),
        "sender_last_seen_at should be bumped even when the reader has read_all_conversations"
    );
    assert!(
        after.receiver_last_seen_at.is_none(),
        "receiver_last_seen_at should remain untouched"
    );
}

async fn delete_conversations<S>(service: &S, token: &str, conversation_ids: &[i64]) -> StatusCode
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let req = test::TestRequest::delete()
        .uri("/api/conversations")
        .insert_header(auth_header(token))
        .set_json(DeleteConversationsForm {
            conversation_ids: conversation_ids.to_vec(),
        })
        .to_request();
    test::call_service(service, req).await.status()
}

async fn get_conversation_status<S>(service: &S, token: &str, conversation_id: i64) -> StatusCode
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let req = test::TestRequest::get()
        .uri(&format!("/api/conversations?id={conversation_id}"))
        .insert_header(auth_header(token))
        .to_request();
    test::call_service(service, req).await.status()
}

async fn send_message<S>(service: &S, token: &str, conversation_id: i64) -> ServiceResponse
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let req = test::TestRequest::post()
        .uri("/api/conversations/messages")
        .insert_header(auth_header(token))
        .set_json(UserCreatedConversationMessage {
            conversation_id,
            content: "Anyone here?".into(),
        })
        .to_request();
    test::call_service(service, req).await
}

async fn list_conversation_ids<S>(service: &S, token: &str, all_conversations: bool) -> Vec<i64>
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let req = test::TestRequest::get()
        .uri(&format!("/api/search/conversations?page=1&page_size=50&search_titles_only=true&order_by_column=created_at&order_by_direction=asc&all_conversations={all_conversations}"))
        .insert_header(auth_header(token))
        .to_request();
    let conversations: PaginatedResults<ConversationSearchResult> =
        call_and_read_body_json(service, req).await;
    assert_eq!(
        conversations.total_items,
        conversations.results.len() as i64
    );
    let mut ids: Vec<i64> = conversations
        .results
        .iter()
        .map(|conversation| conversation.conversation_id)
        .collect();
    ids.sort();
    ids
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_deleting_conversations_hides_them_from_the_deleting_user_only(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, sender) = create_test_app_and_login(pool, TestUser::Standard).await;
    let receiver = login_as(&service, TestUser::EditArtist).await;

    // locked conversations can be deleted
    let status = delete_conversations(&service, &sender.token, &[100, 101]).await;
    assert_eq!(status, StatusCode::OK);

    assert_eq!(
        get_conversation_status(&service, &sender.token, 101).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        list_conversation_ids(&service, &sender.token, false).await,
        vec![102]
    );
    assert_eq!(
        send_message(&service, &sender.token, 101).await.status(),
        StatusCode::NOT_FOUND
    );

    let conversation = read_conversation(&service, &receiver.token, 101).await;
    assert!(conversation.sender_deleted_at.is_some());
    assert!(conversation.receiver_deleted_at.is_none());
    assert_eq!(
        list_conversation_ids(&service, &receiver.token, false).await,
        vec![100, 101]
    );

    let resp = send_message(&service, &receiver.token, 101).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(
        body.to_string()
            .contains("conversation deleted by the other user")
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_conversation_deleted_by_both_users_stays_visible_to_staff(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, sender) = create_test_app_and_login(pool, TestUser::Standard).await;
    let receiver = login_as(&service, TestUser::EditArtist).await;
    let staff = login_as(&service, TestUser::ReadAllConversationsThirdParty).await;

    for token in [&sender.token, &receiver.token] {
        assert_eq!(
            delete_conversations(&service, token, &[101]).await,
            StatusCode::OK
        );
        assert_eq!(
            get_conversation_status(&service, token, 101).await,
            StatusCode::NOT_FOUND
        );
    }

    let conversation = read_conversation(&service, &staff.token, 101).await;
    assert!(conversation.sender_deleted_at.is_some());
    assert!(conversation.receiver_deleted_at.is_some());
    assert_eq!(
        list_conversation_ids(&service, &staff.token, true).await,
        vec![100, 101, 102]
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_staff_can_still_read_a_conversation_they_deleted(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, staff) =
        create_test_app_and_login(pool, TestUser::ReadAllConversationsMember).await;

    assert_eq!(
        delete_conversations(&service, &staff.token, &[102]).await,
        StatusCode::OK
    );

    assert!(
        list_conversation_ids(&service, &staff.token, false)
            .await
            .is_empty()
    );
    let conversation = read_conversation(&service, &staff.token, 102).await;
    assert!(conversation.sender_deleted_at.is_some());
}

#[sqlx::test(fixtures("with_test_users", "with_test_conversation"))]
async fn test_conversations_can_be_marked_as_read_and_unread(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, receiver) = create_test_app_and_login(pool, TestUser::EditArtist).await;
    let sender = login_as(&service, TestUser::Standard).await;

    for (read, expected_unread) in [(true, 0), (false, 2)] {
        let req = test::TestRequest::put()
            .uri("/api/conversations/read-status")
            .insert_header(auth_header(&receiver.token))
            .set_json(UpdateConversationsReadStatusForm {
                conversation_ids: vec![100, 101],
                read,
            })
            .to_request();
        assert_eq!(
            test::call_service(&service, req).await.status(),
            StatusCode::OK
        );

        let req = test::TestRequest::get()
            .uri("/api/notifications/counts")
            .insert_header(auth_header(&receiver.token))
            .to_request();
        let counts: NotificationCounts = call_and_read_body_json(&service, req).await;
        assert_eq!(counts.conversations, expected_unread);
    }

    // the read status of the other user is left untouched
    let conversation = read_conversation(&service, &sender.token, 101).await;
    assert_eq!(conversation.sender_last_seen_at, fixture_anchor());
}
