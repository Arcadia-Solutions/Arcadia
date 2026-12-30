use std::{collections::HashMap, sync::Arc};

use actix_web::{
    http::{Method, StatusCode},
    test::{self, call_service},
};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{
        series::{EditedSeries, Series, SeriesEnriched},
        title_group::TitleGroupAndAssociatedData,
        user::UserPermission,
    },
};
use serde_json::json;
use sqlx::PgPool;

use crate::common::{
    TestUser, auth_header, authenticated_request, call_and_read_body_json_with_status,
    create_test_app_and_login,
};

#[sqlx::test(fixtures("with_test_users", "with_test_series"))]
async fn test_edit_series(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::EditSeries).await;

    let payload = EditedSeries {
        id: 1,
        name: "Updated Series".to_string(),
        description: "Updated description".to_string(),
        covers: vec!["https://example.com/updated-cover.jpg".to_string()],
        banners: vec!["https://example.com/updated-banner.jpg".to_string()],
    };

    let req = test::TestRequest::put()
        .uri("/api/series")
        .insert_header(auth_header(&user.token))
        .set_json(&payload)
        .to_request();

    let series: Series = call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(series.name, payload.name);
    assert_eq!(series.description, payload.description);
    assert_eq!(series.covers, payload.covers);
    assert_eq!(series.banners, Some(payload.banners));
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_series",
    "with_test_title_group",
    "with_test_title_group_tag",
    "with_test_title_group_tag_applied"
))]
async fn test_add_title_group_to_series(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (standard_service, standard_user) =
        create_test_app_and_login(pool.clone(), TestUser::Standard).await;
    let (service, user) = create_test_app_and_login(pool, TestUser::EditTitleGroup).await;

    // title group 1 was created by another user, so only a title group editor can add it
    for (service, user, expected_status) in [
        (&standard_service, &standard_user, StatusCode::FORBIDDEN),
        (&service, &user, StatusCode::OK),
    ] {
        let req = test::TestRequest::post()
            .uri("/api/series/title-group")
            .insert_header(auth_header(&user.token))
            .set_json(serde_json::json!({
                "series_id": 1,
                "title_group_id": 1
            }))
            .to_request();
        assert_eq!(call_service(service, req).await.status(), expected_status);
    }

    let req = test::TestRequest::get()
        .uri("/api/title-groups?id=1")
        .insert_header(auth_header(&user.token))
        .to_request();

    let title_group: TitleGroupAndAssociatedData =
        call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;

    assert_eq!(title_group.title_group.id, 1);
    assert_eq!(title_group.title_group.series_id, Some(1));

    let request = authenticated_request(Method::GET, "/api/series?id=1", &user.token, None);
    let series: SeriesEnriched =
        call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;
    assert_eq!(series.tags, HashMap::from([("action".to_string(), 1)]));
}

#[sqlx::test(fixtures("with_test_users", "with_test_series", "with_test_title_group"))]
async fn test_remove_title_group_from_series_without_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (editor_service, editor) =
        create_test_app_and_login(pool.clone(), TestUser::EditTitleGroup).await;
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    // First assign the title group to the series
    let req = test::TestRequest::post()
        .uri("/api/series/title-group")
        .insert_header(auth_header(&editor.token))
        .set_json(serde_json::json!({
            "series_id": 1,
            "title_group_id": 1
        }))
        .to_request();
    let _ = call_service(&editor_service, req).await;

    // Try to remove without permission
    let req = test::TestRequest::delete()
        .uri("/api/series/title-group")
        .insert_header(auth_header(&user.token))
        .set_json(serde_json::json!({
            "series_id": 1,
            "title_group_id": 1
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Verify the title group is still assigned to the series
    let req = test::TestRequest::get()
        .uri("/api/title-groups?id=1")
        .insert_header(auth_header(&user.token))
        .to_request();

    let title_group: TitleGroupAndAssociatedData =
        call_and_read_body_json_with_status(&service, req, StatusCode::OK).await;
    assert_eq!(title_group.title_group.series_id, Some(1));
}

#[sqlx::test(fixtures("with_test_users", "with_test_series", "with_test_title_group"))]
async fn test_remove_title_group_from_series_with_permission(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) =
        create_test_app_and_login(pool.clone(), TestUser::RemoveTitleGroupFromSeries).await;

    // First assign the title group to the series
    let req = test::TestRequest::post()
        .uri("/api/series/title-group")
        .insert_header(auth_header(&user.token))
        .set_json(serde_json::json!({
            "series_id": 1,
            "title_group_id": 1
        }))
        .to_request();
    let _ = call_service(&service, req).await;

    // Now remove with the correct permission
    let req = test::TestRequest::delete()
        .uri("/api/series/title-group")
        .insert_header(auth_header(&user.token))
        .set_json(serde_json::json!({
            "series_id": 1,
            "title_group_id": 1
        }))
        .to_request();

    let resp = call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // Verify the title group is no longer assigned to the series
    let title_group = pool.find_title_group(1).await.unwrap();
    assert_eq!(title_group.series_id, None);
}

#[sqlx::test(fixtures("with_test_users", "with_test_series", "with_test_title_group"))]
async fn test_create_then_delete_series(pool: PgPool) {
    let connection_pool = Arc::new(ConnectionPool::with_pg_pool(pool.clone()));
    connection_pool
        .update_user_permissions(100, &[UserPermission::DeleteSeries])
        .await
        .unwrap();
    let (service, user) = create_test_app_and_login(connection_pool, TestUser::Standard).await;
    sqlx::query("SELECT setval('series_id_seq', 1)")
        .execute(&pool)
        .await
        .unwrap();

    let payload = json!({
        "name": "New Series",
        "description": "A new series",
        "covers": ["https://example.com/new-cover.jpg"],
        "banners": ["https://example.com/new-banner.jpg"]
    });
    let request = authenticated_request(
        Method::POST,
        "/api/series",
        &user.token,
        Some(payload.clone()),
    );
    let series: Series =
        call_and_read_body_json_with_status(&service, request, StatusCode::CREATED).await;
    assert_eq!(series.id, 2);
    assert_eq!(series.created_by_id, 100);
    let created = json!(series);
    for (field, value) in payload.as_object().unwrap() {
        assert_eq!(&created[field], value, "{field}");
    }

    sqlx::query("UPDATE title_groups SET series_id = id")
        .execute(&pool)
        .await
        .unwrap();
    for (id, expected_status) in [
        (999, StatusCode::NOT_FOUND),
        (2, StatusCode::OK),
        (2, StatusCode::NOT_FOUND),
    ] {
        let uri = format!("/api/series?id={id}");
        let request = authenticated_request(Method::DELETE, &uri, &user.token, None);
        let status = call_service(&service, request).await.status();
        assert_eq!(status, expected_status, "{id}");
    }

    // its title groups are kept, out of any series
    let remaining_series: Vec<i64> = sqlx::query_scalar("SELECT id FROM series")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(remaining_series, [1]);
    let title_groups: Vec<(i32, Option<i64>)> =
        sqlx::query_as("SELECT id, series_id FROM title_groups ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(title_groups, [(1, Some(1)), (2, None)]);
}
