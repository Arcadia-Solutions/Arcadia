use crate::{common, mocks};

use std::sync::Arc;

use actix_web::{http::StatusCode, test};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::{
        archive_container::{
            ArchiveContainer, ArchiveContainerWithTorrents, EditedArchiveContainer,
        },
        peer::PublicPeer,
    },
};
use mocks::mock_redis::MockRedisPool;
use serde_json::json;
use sqlx::PgPool;

use crate::common::{TestUser, auth_header, call_and_read_body_json_with_status};

#[sqlx::test(fixtures("with_test_users"))]
async fn test_create_edit_and_delete_archive_container(pool: PgPool) {
    let service = common::create_test_app(
        Arc::new(ConnectionPool::with_pg_pool(pool)),
        MockRedisPool::default(),
    )
    .await;
    let user = common::login_as(&service, TestUser::Standard).await;

    let create_request = || {
        test::TestRequest::post()
            .uri("/api/archive/containers")
            .insert_header(auth_header(&user.token))
            .set_json(json!({"name": "tank", "max_size": 1000}))
            .to_request()
    };
    let container: ArchiveContainer =
        call_and_read_body_json_with_status(&service, create_request(), StatusCode::CREATED).await;

    let response = test::call_service(&service, create_request()).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::put()
        .uri("/api/archive/containers")
        .insert_header(auth_header(&user.token))
        .set_json(json!({"id": container.id, "name": "renamed", "max_size": 2000}))
        .to_request();
    let edited: ArchiveContainer =
        call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;
    assert_eq!((edited.name.as_str(), edited.max_size), ("renamed", 2000));

    let delete_request = || {
        test::TestRequest::delete()
            .uri(&format!("/api/archive/containers?id={}", container.id))
            .insert_header(auth_header(&user.token))
            .to_request()
    };
    let response = test::call_service(&service, delete_request()).await;
    assert_eq!(response.status(), StatusCode::OK);
    let response = test::call_service(&service, delete_request()).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_archive_container"
))]
async fn test_assign_and_release_archived_torrents(pool: PgPool) {
    let service = common::create_test_app(
        Arc::new(ConnectionPool::with_pg_pool(pool.clone())),
        MockRedisPool::default(),
    )
    .await;
    let user = common::login_as(&service, TestUser::Standard).await;
    let pool = ConnectionPool::with_pg_pool(pool);

    // container 1 is filled with both torrents, the one with the fewest keepers first. Each
    // assignment counts right away: container 2 only gets torrent 2, since user 101 seeds
    // torrent 1, and containers 3 and 4 get nothing as both torrents have enough keepers
    assert_eq!(
        pool.assign_torrents_to_archive_containers(2, 4500)
            .await
            .unwrap(),
        3
    );
    assert_eq!(
        pool.assign_torrents_to_archive_containers(2, 4500)
            .await
            .unwrap(),
        0
    );

    let request = test::TestRequest::get()
        .uri("/api/archive/containers")
        .insert_header(auth_header(&user.token))
        .to_request();
    let containers: Vec<ArchiveContainerWithTorrents> =
        call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;
    assert_eq!(containers.len(), 1);
    let torrent_ids: Vec<i32> = containers[0]
        .torrents
        .iter()
        .map(|torrent| torrent.torrent_id)
        .collect();
    assert_eq!(torrent_ids, vec![2, 1]);
    assert_eq!(
        containers[0].torrents[1].info_hash,
        "112233445566778899aabbccddeeff0011223344"
    );
    assert_eq!(
        containers[0].torrents[1].title_group.name,
        "Love Me Do / P.S. I Love You"
    );

    // shrinking container 1 to the size of torrent 2 releases the most recently assigned torrent 1,
    // which goes to container 3 as container 1 has no space left
    let shrunk_container = EditedArchiveContainer {
        id: 1,
        name: "tank".to_string(),
        max_size: containers[0].torrents[0].size,
    };
    pool.update_archive_container(&shrunk_container, 100)
        .await
        .unwrap();
    assert_eq!(pool.release_archived_torrents(4, 4500).await.unwrap(), 1);
    assert_eq!(
        pool.assign_torrents_to_archive_containers(2, 4500)
            .await
            .unwrap(),
        1
    );

    // torrent 1 has 2 seeders who don't archive it, torrent 2 has 1, see the fixture
    assert_eq!(pool.release_archived_torrents(2, 4500).await.unwrap(), 0);
    assert_eq!(pool.release_archived_torrents(1, 4500).await.unwrap(), 1);
    assert_eq!(pool.release_archived_torrents(0, 4500).await.unwrap(), 2);
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_archive_container"
))]
async fn test_archivist_is_marked_in_the_torrent_peers(pool: PgPool) {
    let service = common::create_test_app(
        Arc::new(ConnectionPool::with_pg_pool(pool.clone())),
        MockRedisPool::default(),
    )
    .await;
    let user = common::login_as(&service, TestUser::ViewTorrentPeersAndActivities).await;
    // user 100 archives torrent 1, the other peers don't
    ConnectionPool::with_pg_pool(pool)
        .assign_torrents_to_archive_containers(2, 4500)
        .await
        .unwrap();

    let request = test::TestRequest::get()
        .uri("/api/torrents/peers?torrent_id=1")
        .insert_header(auth_header(&user.token))
        .to_request();
    let peers: Vec<PublicPeer> =
        call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;

    let mut archivist_flag_by_user_id: Vec<(i32, bool)> = peers
        .iter()
        .map(|peer| (peer.user.id, peer.archivist))
        .collect();
    archivist_flag_by_user_id.sort();
    assert_eq!(
        archivist_flag_by_user_id,
        vec![
            (100, true),
            (101, false),
            (101, false),
            (102, false),
            (106, false)
        ]
    );
}

#[sqlx::test(fixtures(
    "with_test_users",
    "with_test_title_group",
    "with_test_edition_group",
    "with_test_torrent",
    "with_test_archive_container",
    "with_test_stale_archivist"
))]
async fn test_stale_archivist_is_not_counted(pool: PgPool) {
    let service = common::create_test_app(
        Arc::new(ConnectionPool::with_pg_pool(pool.clone())),
        MockRedisPool::default(),
    )
    .await;
    let user = common::login_as(&service, TestUser::Standard).await;

    // torrent 2 is only kept by its seeder, so it is handed to user 100 despite user 104's archive
    assert_eq!(
        ConnectionPool::with_pg_pool(pool)
            .assign_torrents_to_archive_containers(1, 4500)
            .await
            .unwrap(),
        1
    );

    let request = test::TestRequest::get()
        .uri("/api/archive/containers")
        .insert_header(auth_header(&user.token))
        .to_request();
    let containers: Vec<ArchiveContainerWithTorrents> =
        call_and_read_body_json_with_status(&service, request, StatusCode::OK).await;
    let torrent_ids: Vec<i32> = containers[0]
        .torrents
        .iter()
        .map(|torrent| torrent.torrent_id)
        .collect();
    assert_eq!(torrent_ids, vec![2]);
}
