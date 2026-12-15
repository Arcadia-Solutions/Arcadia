use crate::common::{
    TestUser, authenticated_request, create_test_app, create_test_app_and_login, login_as,
};
use crate::mocks::mock_redis::MockRedisPool;
use actix_web::http::{Method, StatusCode};
use actix_web::test;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::{
    edition_group::{BookFormat, EditionGroupDetails},
    title_group::{ContentType, EditedTitleGroup},
    torrent::TorrentMedia,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

fn edited_title_group(name: &str) -> Option<Value> {
    Some(json!({
        "id": 1,
        "master_group_id": null,
        "name": name,
        "name_aliases": [],
        "description": "description",
        "platform": null,
        "original_language": null,
        "original_release_date": null,
        "original_release_date_only_year_known": false,
        "tagline": null,
        "country_from": null,
        "covers": [],
        "external_links": [],
        "trailers": [],
        "category": null,
        "content_type": "music",
        "screenshots": [],
    }))
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_title_group_can_only_be_edited_by_its_creator_or_with_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(Arc::clone(&pool), MockRedisPool::default()).await;
    let standard_user = login_as(&service, TestUser::Standard).await;
    let editor = login_as(&service, TestUser::EditTitleGroup).await;

    let request = authenticated_request(
        Method::PUT,
        "/api/title-groups",
        &standard_user.token,
        edited_title_group("vandalized"),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = authenticated_request(
        Method::PUT,
        "/api/title-groups",
        &editor.token,
        edited_title_group("edited by staff"),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        pool.find_title_group(1).await.unwrap().name,
        "edited by staff"
    );
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_title_group_created_by_basic_user"
))]
async fn test_title_group_can_be_edited_by_its_creator(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(
        Arc::clone(&pool),
        MockRedisPool::default(),
        TestUser::Standard,
    )
    .await;

    let request = authenticated_request(
        Method::PUT,
        "/api/title-groups",
        &user.token,
        edited_title_group("edited by creator"),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        pool.find_title_group(1).await.unwrap().name,
        "edited by creator"
    );
}

#[sqlx::test(fixtures("with_test_users", "with_merge_title_groups"))]
async fn test_changing_the_content_type_clears_the_attributes_of_the_previous_media_kind(
    pool: PgPool,
) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let mut edited_title_group: EditedTitleGroup =
        serde_json::from_value(edited_title_group("Target Title Group").unwrap()).unwrap();
    edited_title_group.id = 11;

    edited_title_group.content_type = ContentType::Software;
    pool.update_title_group(&edited_title_group, 11)
        .await
        .unwrap();
    assert!(matches!(
        pool.find_torrent(11).await.unwrap().media.0,
        TorrentMedia::Software { .. }
    ));

    // the flac audio codec of the music torrent was cleared when it became software
    edited_title_group.content_type = ContentType::Music;
    pool.update_title_group(&edited_title_group, 11)
        .await
        .unwrap();
    assert!(matches!(
        pool.find_torrent(11).await.unwrap().media.0,
        TorrentMedia::Music {
            audio_codec: None,
            ..
        }
    ));
    // the editions of a title group becoming a book are ebooks until edited
    edited_title_group.content_type = ContentType::Book;
    pool.update_title_group(&edited_title_group, 11)
        .await
        .unwrap();
    assert!(matches!(
        pool.find_edition_group(11).await.unwrap().details.0,
        EditionGroupDetails::Book {
            book_format: BookFormat::Ebook,
            ..
        }
    ));
    assert!(matches!(
        pool.find_torrent(11).await.unwrap().media.0,
        TorrentMedia::Ebook { .. }
    ));
}
