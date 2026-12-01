use crate::{common, mocks};

use actix_web::http::StatusCode;
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::{
    forum::{EditedForumPost, ForumPost, UserCreatedForumPost},
    notification::{NotificationCounts, Notifications},
    title_group_comment::{
        EditedTitleGroupComment, TitleGroupComment, UserCreatedTitleGroupComment,
    },
    torrent_request_comment::TorrentRequestComment,
};
use common::{TestUser, auth_header, create_test_app_and_login};
use mocks::mock_redis::MockRedisPool;
use sqlx::PgPool;
use std::sync::Arc;

async fn unread_notifications<S>(service: &S, token: &str) -> Notifications
where
    S: actix_web::dev::Service<
            actix_http::Request,
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
        >,
{
    let req = test::TestRequest::get()
        .uri("/api/notifications?include_read=false")
        .insert_header(auth_header(token))
        .to_request();
    common::call_and_read_body_json(service, req).await
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread"
))]
async fn test_forum_post_mentions_notify_on_creation_and_only_new_ones_on_edit(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, author) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::Standard).await;
    let (title_group_comment_editor_service, title_group_comment_editor) =
        create_test_app_and_login(
            pool.clone(),
            MockRedisPool::default(),
            TestUser::EditTitleGroupComment,
        )
        .await;
    let (artist_editor_service, artist_editor) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::EditArtist)
            .await;

    // mentions of existing users are linked, the self mention doesn't notify, quotes, unknown
    // usernames, email addresses and urls are ignored, and the double mention notifies once
    let req = test::TestRequest::post()
        .uri("/api/forum/post")
        .insert_header(auth_header(&author.token))
        .set_json(UserCreatedForumPost {
            content:
                "[quote]@user_edit_art[/quote] hey @user_edit_tgc and @User_Edit_Tgc, @user_basic @nobody_here mail@user_edit_art https://site.com/@user_edit_art"
                    .into(),
            forum_thread_id: 100,
        })
        .to_request();
    let post: ForumPost =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;
    assert_eq!(
        post.content,
        "[quote]@user_edit_art[/quote] hey [url=/user/103]@user_edit_tgc[/url] and [url=/user/103]@user_edit_tgc[/url], [url=/user/100]@user_basic[/url] @nobody_here mail@user_edit_art https://site.com/@user_edit_art"
    );

    let notifications = unread_notifications(
        &title_group_comment_editor_service,
        &title_group_comment_editor.token,
    )
    .await;
    assert_eq!(notifications.mentions.len(), 1);
    assert_eq!(notifications.mentions[0].forum_post_id, Some(post.id));
    assert_eq!(notifications.mentions[0].forum_thread_id, Some(100));
    assert_eq!(
        notifications.mentions[0].mentioned_by.username,
        "user_basic"
    );
    assert!(
        unread_notifications(&artist_editor_service, &artist_editor.token)
            .await
            .mentions
            .is_empty()
    );
    assert!(
        unread_notifications(&service, &author.token)
            .await
            .mentions
            .is_empty()
    );

    let req = test::TestRequest::put()
        .uri("/api/forum/post")
        .insert_header(auth_header(&author.token))
        .set_json(EditedForumPost {
            id: post.id,
            content: "hey @user_edit_tgc and @user_edit_art".into(),
            sticky: false,
            locked: false,
        })
        .to_request();
    let edited_post: ForumPost =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;
    assert_eq!(
        edited_post.content,
        "hey [url=/user/103]@user_edit_tgc[/url] and [url=/user/101]@user_edit_art[/url]"
    );

    assert_eq!(
        unread_notifications(
            &title_group_comment_editor_service,
            &title_group_comment_editor.token
        )
        .await
        .mentions
        .len(),
        1
    );
    assert_eq!(
        unread_notifications(&artist_editor_service, &artist_editor.token)
            .await
            .mentions
            .len(),
        1
    );

    let req = test::TestRequest::get()
        .uri("/api/notifications/counts")
        .insert_header(auth_header(&title_group_comment_editor.token))
        .to_request();
    let counts: NotificationCounts =
        common::call_and_read_body_json(&title_group_comment_editor_service, req).await;
    assert_eq!(counts.mentions, 1);

    // opening the thread marks its mentions as read
    let req = test::TestRequest::get()
        .uri("/api/forum/thread?id=100")
        .insert_header(auth_header(&title_group_comment_editor.token))
        .to_request();
    let response = test::call_service(&title_group_comment_editor_service, req).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        unread_notifications(
            &title_group_comment_editor_service,
            &title_group_comment_editor.token
        )
        .await
        .mentions
        .is_empty()
    );
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_forum_category",
    "with_test_forum_sub_category",
    "with_test_forum_thread",
    "with_test_forum_access_restrictions",
    "with_test_basic_user_allowed_in_restricted_forum_sub_category"
))]
async fn test_mention_in_hidden_forum_thread_does_not_notify(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, author) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::Standard).await;
    let (title_group_comment_editor_service, title_group_comment_editor) =
        create_test_app_and_login(
            pool.clone(),
            MockRedisPool::default(),
            TestUser::EditTitleGroupComment,
        )
        .await;

    let req = test::TestRequest::post()
        .uri("/api/forum/post")
        .insert_header(auth_header(&author.token))
        .set_json(UserCreatedForumPost {
            content: "@user_edit_tgc".into(),
            forum_thread_id: 103,
        })
        .to_request();
    let _: ForumPost =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    assert!(
        unread_notifications(
            &title_group_comment_editor_service,
            &title_group_comment_editor.token
        )
        .await
        .mentions
        .is_empty()
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_title_group_comment_mentions_notify_on_creation_and_edit(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, author) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::Standard).await;
    let (title_group_comment_editor_service, title_group_comment_editor) =
        create_test_app_and_login(
            pool.clone(),
            MockRedisPool::default(),
            TestUser::EditTitleGroupComment,
        )
        .await;
    let (artist_editor_service, artist_editor) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::EditArtist)
            .await;

    let req = test::TestRequest::post()
        .uri("/api/title-groups/comments")
        .insert_header(auth_header(&author.token))
        .set_json(UserCreatedTitleGroupComment {
            content: "@user_edit_tgc".into(),
            title_group_id: 1,
            refers_to_torrent_id: None,
            answers_to_comment_id: None,
        })
        .to_request();
    let comment: TitleGroupComment =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;

    let req = test::TestRequest::put()
        .uri(&format!("/api/title-groups/comments/{}", comment.id))
        .insert_header(auth_header(&author.token))
        .set_json(EditedTitleGroupComment {
            content: "[url=/user/103]@user_edit_tgc[/url] @user_edit_art".into(),
            locked: false,
        })
        .to_request();
    let edited_comment: TitleGroupComment =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    assert_eq!(
        edited_comment.content,
        "[url=/user/103]@user_edit_tgc[/url] [url=/user/101]@user_edit_art[/url]"
    );

    let notifications = unread_notifications(
        &title_group_comment_editor_service,
        &title_group_comment_editor.token,
    )
    .await;
    assert_eq!(notifications.mentions.len(), 1);
    assert_eq!(
        notifications.mentions[0].title_group_comment_id,
        Some(comment.id)
    );
    assert_eq!(notifications.mentions[0].title_group_id, Some(1));
    assert_eq!(
        unread_notifications(&artist_editor_service, &artist_editor.token)
            .await
            .mentions
            .len(),
        1
    );
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_torrent_request"
))]
async fn test_torrent_request_comment_mention_notifies(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, author) =
        create_test_app_and_login(pool.clone(), MockRedisPool::default(), TestUser::Standard).await;
    let (title_group_comment_editor_service, title_group_comment_editor) =
        create_test_app_and_login(
            pool.clone(),
            MockRedisPool::default(),
            TestUser::EditTitleGroupComment,
        )
        .await;

    let req = test::TestRequest::post()
        .uri("/api/torrent-requests/comment")
        .insert_header(auth_header(&author.token))
        .set_json(serde_json::json!({
            "torrent_request_id": 1,
            "content": "(@user_edit_tgc)"
        }))
        .to_request();
    let comment: TorrentRequestComment =
        common::call_and_read_body_json_with_status(&service, req, StatusCode::CREATED).await;
    assert_eq!(comment.content, "([url=/user/103]@user_edit_tgc[/url])");

    let notifications = unread_notifications(
        &title_group_comment_editor_service,
        &title_group_comment_editor.token,
    )
    .await;
    assert_eq!(notifications.mentions.len(), 1);
    assert_eq!(
        notifications.mentions[0].torrent_request_comment_id,
        Some(comment.id)
    );
    assert_eq!(notifications.mentions[0].torrent_request_id, Some(1));
}
