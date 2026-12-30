use crate::common::{
    TestUser, auth_header, create_test_app_and_login, login_as, read_body_json_data,
};
use actix_http::Request;
use actix_web::{
    Error,
    dev::{Service, ServiceResponse},
    http::{Method, StatusCode},
    test::{TestRequest, call_service},
};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{
        title_group::{ContentType, EditedTitleGroup, TitleGroupCategory},
        user::UserPermission,
    },
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

const LINK: &str = "https://example.com/games/some-game";

async fn send(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    token: &str,
    method: Method,
    uri: &str,
    body: Value,
) -> StatusCode {
    let request = TestRequest::default()
        .method(method)
        .insert_header(auth_header(token))
        .uri(uri)
        .set_json(body)
        .to_request();
    call_service(service, request).await.status()
}

async fn link(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    token: &str,
    title_group_id: i32,
    other_title_group_id: i32,
) -> StatusCode {
    let body =
        json!({ "title_group_id": title_group_id, "other_title_group_id": other_title_group_id });
    send(
        service,
        token,
        Method::POST,
        "/api/master-groups/title-group",
        body,
    )
    .await
}

async fn unlink(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    token: &str,
    title_group_id: i32,
) -> StatusCode {
    let body = json!({ "title_group_id": title_group_id });
    send(
        service,
        token,
        Method::DELETE,
        "/api/master-groups/title-group",
        body,
    )
    .await
}

async fn edit_master_group(
    service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
    token: &str,
    master_group_id: Option<i32>,
    links: &[&str],
) -> StatusCode {
    let body = json!({ "id": master_group_id, "name": "Renamed Game", "external_links": links });
    send(service, token, Method::PUT, "/api/master-groups", body).await
}

async fn master_group_of(pool: &ConnectionPool, title_group_id: i32) -> Option<i32> {
    pool.find_title_group(title_group_id)
        .await
        .unwrap()
        .master_group_id
}

async fn count_master_groups(pg_pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM master_groups")
        .fetch_one(pg_pool)
        .await
        .unwrap()
}

#[sqlx::test(fixtures("with_test_users", "with_test_software_title_groups"))]
async fn test_platforms_share_the_links_of_their_master_group(pool: PgPool) {
    let pg_pool = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    pool.update_user_permissions(100, &[UserPermission::EditTitleGroup])
        .await
        .unwrap();
    let (service, user) = create_test_app_and_login(pool.clone(), TestUser::Standard).await;

    // neither has a master group, then one of them does, on either side
    assert_eq!(link(&service, &user.token, 30, 31).await, StatusCode::OK);
    assert_eq!(link(&service, &user.token, 31, 32).await, StatusCode::OK);
    assert_eq!(link(&service, &user.token, 30, 32).await, StatusCode::OK);
    let master_group_id = master_group_of(&pool, 30).await;
    assert!(master_group_id.is_some());
    assert_eq!(master_group_of(&pool, 31).await, master_group_id);
    assert_eq!(master_group_of(&pool, 32).await, master_group_id);
    assert_eq!(count_master_groups(&pg_pool).await, 1);

    assert_eq!(
        edit_master_group(&service, &user.token, master_group_id, &[LINK]).await,
        StatusCode::OK
    );
    let unnamed = json!({ "id": master_group_id, "name": "", "external_links": [] });
    assert_eq!(
        send(
            &service,
            &user.token,
            Method::PUT,
            "/api/master-groups",
            unnamed
        )
        .await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        edit_master_group(
            &service,
            &user.token,
            master_group_id,
            &["javascript:alert(1)"]
        )
        .await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        edit_master_group(&service, &user.token, Some(9999), &[LINK]).await,
        StatusCode::NOT_FOUND
    );

    let request = TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/title-groups?id=31")
        .to_request();
    let data: Value = read_body_json_data(call_service(&service, request).await).await;
    assert_eq!(
        data["title_group"]["master_group_external_links"],
        json!([LINK])
    );
    // its own links are untouched
    assert_eq!(
        data["title_group"]["external_links"],
        json!(["https://example.com/linux"])
    );
    assert_eq!(data["in_same_master_group"].as_array().unwrap().len(), 2);
    assert_eq!(data["master_group"]["name"], "Renamed Game");
    assert_eq!(data["master_group"]["external_links"], json!([LINK]));

    let request = TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!(
            "/api/search/torrents/lite?title_group_name={LINK}&page=1&page_size=10&order_by_column=torrent_created_at&order_by_direction=desc&title_group_include_empty_groups=true"
        ))
        .to_request();
    let results: Value = read_body_json_data(call_service(&service, request).await).await;
    assert_eq!(results["total_items"], 3);
}

#[sqlx::test(fixtures("with_test_users", "with_test_software_title_groups"))]
async fn test_a_master_group_is_deleted_with_its_last_title_group(pool: PgPool) {
    let pg_pool = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    pool.update_user_permissions(100, &[UserPermission::EditTitleGroup])
        .await
        .unwrap();
    let (service, user) = create_test_app_and_login(pool.clone(), TestUser::Standard).await;

    // unlinked
    assert_eq!(link(&service, &user.token, 30, 31).await, StatusCode::OK);
    assert_eq!(unlink(&service, &user.token, 30).await, StatusCode::OK);
    assert_eq!(master_group_of(&pool, 30).await, None);
    assert_eq!(count_master_groups(&pg_pool).await, 1);
    assert_eq!(unlink(&service, &user.token, 31).await, StatusCode::OK);
    assert_eq!(count_master_groups(&pg_pool).await, 0);

    // merged, the target getting the master group it did not have
    assert_eq!(link(&service, &user.token, 30, 31).await, StatusCode::OK);
    let master_group_id = master_group_of(&pool, 30).await;
    pool.merge_title_groups(30, 32).await.unwrap();
    assert_eq!(master_group_of(&pool, 32).await, master_group_id);

    // deleted
    pool.delete_title_group(31).await.unwrap();
    assert_eq!(count_master_groups(&pg_pool).await, 1);
    pool.delete_title_group(32).await.unwrap();
    assert_eq!(count_master_groups(&pg_pool).await, 0);
}

#[sqlx::test(fixtures("with_test_users", "with_test_software_title_groups"))]
async fn test_master_group_permissions(pool: PgPool) {
    let pg_pool = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    // the user created 30 and 31, but neither 32 nor 33
    let (service, user) = create_test_app_and_login(pool.clone(), TestUser::Standard).await;

    // creating one of the title groups is enough to link them, whichever it is
    assert_eq!(
        link(&service, &user.token, 32, 33).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(link(&service, &user.token, 30, 32).await, StatusCode::OK);
    assert_eq!(link(&service, &user.token, 33, 30).await, StatusCode::OK);

    // the creator of the master group can edit it, not the one of a title group in it
    let master_group_id = master_group_of(&pool, 30).await;
    assert_eq!(
        edit_master_group(&service, &user.token, master_group_id, &[LINK]).await,
        StatusCode::OK
    );
    sqlx::query("UPDATE master_groups SET created_by_id = 1")
        .execute(&pg_pool)
        .await
        .unwrap();
    assert_eq!(
        edit_master_group(&service, &user.token, master_group_id, &[LINK]).await,
        StatusCode::FORBIDDEN
    );

    // only the removed title group matters, whoever created the other ones and the master group
    assert_eq!(
        unlink(&service, &user.token, 32).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(unlink(&service, &user.token, 30).await, StatusCode::OK);
    assert_eq!(master_group_of(&pool, 32).await, master_group_id);

    pool.update_user_permissions(100, &[UserPermission::EditTitleGroup])
        .await
        .unwrap();
    let editor = login_as(&service, TestUser::Standard).await;
    assert_eq!(
        edit_master_group(&service, &editor.token, master_group_id, &[LINK]).await,
        StatusCode::OK
    );
    assert_eq!(unlink(&service, &editor.token, 32).await, StatusCode::OK);
    assert_eq!(link(&service, &editor.token, 32, 33).await, StatusCode::OK);
}

#[sqlx::test(fixtures("with_test_users", "with_test_software_title_groups"))]
async fn test_refused_master_group_links(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    pool.update_user_permissions(100, &[UserPermission::EditTitleGroup])
        .await
        .unwrap();
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    assert_eq!(link(&service, &user.token, 30, 31).await, StatusCode::OK);
    assert_eq!(link(&service, &user.token, 32, 33).await, StatusCode::OK);
    for (other_title_group_id, expected_status) in [
        (30, StatusCode::BAD_REQUEST),
        (9999, StatusCode::NOT_FOUND),
        // a movie
        (34, StatusCode::BAD_REQUEST),
        // in another master group
        (32, StatusCode::CONFLICT),
    ] {
        assert_eq!(
            link(&service, &user.token, 30, other_title_group_id).await,
            expected_status,
            "{other_title_group_id}"
        );
    }
    assert_eq!(
        unlink(&service, &user.token, 9999).await,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_software_title_groups"))]
async fn test_title_groups_of_different_master_groups_are_not_merged(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    pool.update_user_permissions(100, &[UserPermission::EditTitleGroup])
        .await
        .unwrap();
    let (service, user) = create_test_app_and_login(pool.clone(), TestUser::Standard).await;

    assert_eq!(link(&service, &user.token, 30, 31).await, StatusCode::OK);
    assert_eq!(link(&service, &user.token, 32, 33).await, StatusCode::OK);
    for (target_title_group_id, expected_status) in
        [(32, StatusCode::CONFLICT), (31, StatusCode::OK)]
    {
        let uri = format!(
            "/api/title-groups/merge?source_title_group_id=30&target_title_group_id={target_title_group_id}"
        );
        assert_eq!(
            send(&service, &user.token, Method::POST, &uri, json!({})).await,
            expected_status
        );
    }
}

#[sqlx::test(fixtures("with_test_users", "with_test_software_title_groups"))]
async fn test_editing_a_title_group_keeps_its_master_group_while_it_is_software(pool: PgPool) {
    let pg_pool = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool.clone(), TestUser::Standard).await;
    assert_eq!(link(&service, &user.token, 30, 31).await, StatusCode::OK);
    let master_group_id = master_group_of(&pool, 30).await;

    let title_group = pool.find_title_group(30).await.unwrap();
    let mut edited: EditedTitleGroup =
        serde_json::from_value(serde_json::to_value(title_group).unwrap()).unwrap();
    edited.name = String::from("Edited Game");
    let title_group = pool.update_title_group(&edited, 30).await.unwrap();
    assert_eq!(title_group.name, "Edited Game");
    assert_eq!(title_group.master_group_id, master_group_id);

    edited.content_type = ContentType::Movie;
    edited.category = Some(TitleGroupCategory::FeatureFilm);
    let title_group = pool.update_title_group(&edited, 30).await.unwrap();
    assert_eq!(title_group.master_group_id, None);
    assert_eq!(count_master_groups(&pg_pool).await, 1);
}

#[sqlx::test(fixtures("with_test_users", "with_test_software_title_groups"))]
async fn test_concurrent_removals_of_the_last_title_groups_delete_the_master_group(pool: PgPool) {
    let pg_pool = pool.clone();
    let pool = ConnectionPool::with_pg_pool(pool);
    for _ in 0..20 {
        pool.link_title_groups_in_master_group(30, 31, 100)
            .await
            .unwrap();
        tokio::try_join!(
            pool.remove_title_group_from_master_group(30),
            pool.remove_title_group_from_master_group(31)
        )
        .unwrap();
        assert_eq!(count_master_groups(&pg_pool).await, 0);
    }
}
