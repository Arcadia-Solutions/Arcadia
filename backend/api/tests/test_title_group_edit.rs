use crate::common::{
    TestUser, assert_validation, authenticated_request, create_test_app, create_test_app_and_login,
    create_test_app_with_config, login_as,
};
use actix_web::http::{Method, StatusCode};
use actix_web::test;
use arcadia_api::config::Config;
use arcadia_storage::connection_pool::ConnectionPool;
use arcadia_storage::models::{
    edition_group::{BookFormat, EditionGroupDetails},
    title_group::{
        ContentType, EditedTitleGroup, TitleGroupCategory, UserCreatedTitleGroup,
        create_default_title_group,
    },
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
        "description": "a description",
        "platform": null,
        "original_language": null,
        "original_release_date": "1962-10-05",
        "original_release_date_only_year_known": false,
        "tagline": null,
        "country_from": null,
        "covers": [],
        "external_links": [],
        "trailers": [],
        "category": "Single",
        "content_type": "music",
        "screenshots": [],
    }))
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_title_group_can_only_be_edited_by_its_creator_or_with_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(Arc::clone(&pool)).await;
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
    let (service, user) = create_test_app_and_login(Arc::clone(&pool), TestUser::Standard).await;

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
    edited_title_group.category = None;

    edited_title_group.content_type = ContentType::Software;
    pool.update_title_group(&edited_title_group, 11)
        .await
        .unwrap();
    assert!(matches!(
        pool.find_torrent(11).await.unwrap().media,
        TorrentMedia::Software { .. }
    ));

    // the flac audio codec of the music torrent was cleared when it became software
    edited_title_group.content_type = ContentType::Music;
    pool.update_title_group(&edited_title_group, 11)
        .await
        .unwrap();
    assert!(matches!(
        pool.find_torrent(11).await.unwrap().media,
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
        pool.find_edition_group(11).await.unwrap().details,
        EditionGroupDetails::Book {
            book_format: BookFormat::Ebook,
            ..
        }
    ));
    assert!(matches!(
        pool.find_torrent(11).await.unwrap().media,
        TorrentMedia::Ebook { .. }
    ));
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_only_the_enabled_content_types_can_be_given_to_a_title_group(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let mut config = Config::load();
    config.content_types = vec![ContentType::Book];
    let service = create_test_app_with_config(pool, config).await;
    let uploader = login_as(&service, TestUser::Standard).await;
    let editor = login_as(&service, TestUser::EditTitleGroup).await;

    let movie = UserCreatedTitleGroup {
        name: "a movie".into(),
        description: "a description".into(),
        category: Some(TitleGroupCategory::FeatureFilm),
        content_type: ContentType::Movie,
        covers: vec![],
        external_links: vec![],
        trailers: vec![],
        ..create_default_title_group()
    };
    let request = authenticated_request(
        Method::POST,
        "/api/title-groups",
        &uploader.token,
        Some(json!(movie)),
    );
    let response = test::call_service(&service, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = test::read_body(response).await;
    let body = String::from_utf8_lossy(&body);
    assert!(body.contains("content type is not enabled"), "{body}");

    // the music title group of the fixture stays editable, but can not become software
    let request = authenticated_request(
        Method::PUT,
        "/api/title-groups",
        &editor.token,
        edited_title_group("edited"),
    );
    assert_eq!(
        test::call_service(&service, request).await.status(),
        StatusCode::OK
    );

    let mut software = edited_title_group("edited").unwrap();
    software["content_type"] = json!("software");
    let request = authenticated_request(
        Method::PUT,
        "/api/title-groups",
        &editor.token,
        Some(software),
    );
    assert_eq!(
        test::call_service(&service, request).await.status(),
        StatusCode::BAD_REQUEST
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_title_group_form_is_properly_validated(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app(pool).await;
    let uploader = login_as(&service, TestUser::Standard).await;
    let editor = login_as(&service, TestUser::EditTitleGroup).await;

    for (method, token, success) in [
        (Method::POST, &uploader.token, StatusCode::CREATED),
        (Method::PUT, &editor.token, StatusCode::OK),
    ] {
        for (changes, expected_error) in [
            (json!({ "name": "" }), Some("the name is required")),
            (
                json!({ "description": "too short" }),
                Some("the description must have at least 10 characters"),
            ),
            (
                json!({ "category": null }),
                Some("the category is required"),
            ),
            (
                json!({ "original_release_date": null }),
                Some("the release date is required"),
            ),
            // books have categories but their release date is optional, podcasts are the opposite
            (
                json!({
                    "content_type": "book", "category": "Book", "original_release_date": null
                }),
                None,
            ),
            (json!({ "content_type": "podcast", "category": null }), None),
        ] {
            let mut body = edited_title_group("name").unwrap();
            body["tags"] = json!([]);
            body["affiliated_artists"] = json!([]);
            for (field, value) in changes.as_object().unwrap() {
                body[field] = value.clone();
            }
            let request =
                authenticated_request(method.clone(), "/api/title-groups", token, Some(body));
            assert_validation(&service, request, success, expected_error).await;
        }
    }
}
