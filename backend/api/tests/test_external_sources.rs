use crate::common;

use actix_http::Request;
use actix_web::{
    App, Error,
    dev::{Service, ServiceResponse},
    http::StatusCode,
    test,
};
use arcadia_api::{
    build_http_client,
    config::{Config, ExternalSourcePlugin},
    handlers::external_db::get_igdb_data::build_igdb_client,
};
use arcadia_storage::{
    connection_pool::ConnectionPool,
    models::title_group::{ContentType, UserCreatedTitleGroup, create_default_title_group},
};
use common::{
    TestUser, arcadia_with_igdb_games, arcadia_with_plugin, auth_header, call_and_read_body_json,
    call_and_read_body_json_with_status, create_test_app_and_login, login_as, spawn_http_server,
    website,
};
use serde::Deserialize;
use sqlx::PgPool;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Deserialize)]
struct ExternalSourceResponse {
    id: String,
    sources: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct UploadInformation {
    external_sources: Vec<ExternalSourceResponse>,
}

#[derive(Deserialize)]
struct ScrapedTitleGroup {
    tags: Vec<String>,
    external_links: Vec<String>,
}

#[derive(Deserialize)]
struct ScrapedArtist {
    name: String,
}

#[derive(Deserialize)]
struct ScrapedAffiliatedArtist {
    roles: Vec<String>,
    nickname: Option<String>,
    artist: ScrapedArtist,
}

#[derive(Deserialize)]
struct ExternalDBData {
    title_group: ScrapedTitleGroup,
    affiliated_artists: Vec<ScrapedAffiliatedArtist>,
    existing_title_group_id: Option<i32>,
}

#[derive(Deserialize)]
struct ErrorResponse {
    error: String,
}

async fn create_test_app_with_plugin(
    pool: Arc<ConnectionPool>,
    plugin: ExternalSourcePlugin,
) -> impl Service<Request, Response = ServiceResponse, Error = Error> {
    test::init_service(
        App::new()
            .app_data(arcadia_with_plugin(pool, plugin).await)
            .configure(arcadia_api::routes::init),
    )
    .await
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_upload_information_lists_the_built_in_external_sources(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/torrents/upload-info")
        .to_request();

    let upload_information = call_and_read_body_json::<UploadInformation, _>(&service, req).await;

    let ids: Vec<&str> = upload_information
        .external_sources
        .iter()
        .map(|external_source| external_source.id.as_str())
        .collect();

    // the sources declared in the `scrapers` section, if any, are appended after the built in ones
    assert!(ids.starts_with(&["isbn", "tmdb", "comic-vine", "musicbrainz", "igdb"]));
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_getting_data_from_an_unknown_external_source_returns_not_found(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/external-sources/unknown?url=https://example.com/something")
        .to_request();

    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group_tag_synonyms"))]
async fn test_getting_data_from_a_plugin(pool: PgPool) {
    let scraped_data = serde_json::json!({
        "title_group": {
            "name": "Some Movie",
            "name_aliases": [],
            "description": "A movie",
            "original_language": null,
            "country_from": null,
            "covers": [],
            "external_links": ["https://example.com/movie/1"],
            "trailers": [],
            "category": null,
            "content_type": "movie",
            // a synonym, a name needing sanitization and a deleted tag
            "tags": ["scifi", "Sci-Fi", "Blu-Ray"],
            "tagline": null,
            "platform": null,
            "original_release_date": null,
            "original_release_date_only_year_known": true,
            "affiliated_artists": [],
            "series_id": null,
            "screenshots": [],
            "master_group_id": null
        },
        "edition_group": null,
        // the same artist twice, with a different role each time
        "affiliated_artists": [
            {"name": "Some Person", "aliases": [], "description": "", "pictures": [], "roles": ["director"], "nickname": null},
            {"name": "Some Person", "aliases": [], "description": "", "pictures": [], "roles": ["writer"], "nickname": null},
            {"name": "Another Person", "aliases": [], "description": "", "pictures": [], "roles": ["actor"], "nickname": "The Hero"}
        ]
    });
    let (plugin_url, _) = spawn_http_server("200 OK", scraped_data.to_string());

    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app_with_plugin(
        pool,
        ExternalSourcePlugin {
            id: String::from("example"),
            placeholder: String::from("Example url"),
            sources: BTreeMap::from([(String::from("Example"), website(vec![ContentType::Movie]))]),
            title_url: format!("{plugin_url}/scrape"),
            ratings_url: None,
            timeout_seconds: 30,
        },
    )
    .await;
    let user = login_as(&service, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/external-sources/example?url=https://example.com/movie/1")
        .to_request();

    let external_db_data = call_and_read_body_json::<ExternalDBData, _>(&service, req).await;

    assert_eq!(external_db_data.title_group.tags, vec!["science.fiction"]);
    assert_eq!(
        external_db_data.title_group.external_links,
        vec!["https://example.com/movie/1"]
    );

    assert_eq!(external_db_data.affiliated_artists.len(), 2);
    assert_eq!(
        external_db_data.affiliated_artists[0].artist.name,
        "Some Person"
    );
    assert_eq!(
        external_db_data.affiliated_artists[0].roles,
        vec!["director", "writer"]
    );
    assert_eq!(
        external_db_data.affiliated_artists[1].nickname,
        Some(String::from("The Hero"))
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_software_title_groups"))]
async fn test_a_link_shared_by_a_master_group_is_scraped_along_with_its_title_group(pool: PgPool) {
    const LINK: &str = "https://example.com/games/some-game";
    let title_group = UserCreatedTitleGroup {
        external_links: vec![LINK.to_string()],
        content_type: ContentType::Software,
        ..create_default_title_group()
    };
    let (plugin_url, _) = spawn_http_server(
        "200 OK",
        serde_json::json!({ "title_group": title_group, "edition_group": null }).to_string(),
    );
    sqlx::query(
        "WITH master_group AS (
            INSERT INTO master_groups (name, external_links, created_by_id)
            VALUES ('Some Game', ARRAY[$1], 100) RETURNING id
        )
        UPDATE title_groups SET master_group_id = master_group.id FROM master_group
        WHERE title_groups.id IN (30, 31)",
    )
    .bind(LINK)
    .execute(&pool)
    .await
    .unwrap();

    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app_with_plugin(
        pool,
        ExternalSourcePlugin {
            id: String::from("example"),
            placeholder: String::from("Example url"),
            sources: BTreeMap::from([(
                String::from("Example"),
                website(vec![ContentType::Software]),
            )]),
            title_url: format!("{plugin_url}/scrape"),
            ratings_url: None,
            timeout_seconds: 30,
        },
    )
    .await;
    let user = login_as(&service, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!("/api/external-sources/example?url={LINK}"))
        .to_request();
    let external_db_data = call_and_read_body_json::<ExternalDBData, _>(&service, req).await;

    assert_eq!(external_db_data.existing_title_group_id, Some(30));
    assert_eq!(external_db_data.title_group.external_links, vec![LINK]);
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_the_error_a_plugin_answers_with_is_given_to_the_uploader(pool: PgPool) {
    let (plugin_url, _) = spawn_http_server(
        "502 Bad Gateway",
        serde_json::json!({"error": "example.com is unreachable"}).to_string(),
    );

    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app_with_plugin(
        pool,
        ExternalSourcePlugin {
            id: String::from("example"),
            placeholder: String::from("Example url"),
            sources: BTreeMap::from([(String::from("Example"), website(vec![ContentType::Movie]))]),
            title_url: format!("{plugin_url}/scrape"),
            ratings_url: None,
            timeout_seconds: 30,
        },
    )
    .await;
    let user = login_as(&service, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/external-sources/example?url=https://example.com/movie/1")
        .to_request();

    let error_response = call_and_read_body_json_with_status::<ErrorResponse, _>(
        &service,
        req,
        StatusCode::BAD_GATEWAY,
    )
    .await;

    assert_eq!(error_response.error, "example.com is unreachable");
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_upload_information_lists_the_websites_declared_by_a_plugin(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let service = create_test_app_with_plugin(
        pool,
        ExternalSourcePlugin {
            id: String::from("example"),
            placeholder: String::from("Example url"),
            sources: BTreeMap::from([
                (String::from("Example"), website(vec![ContentType::Movie])),
                (
                    String::from("Other Example"),
                    website(vec![ContentType::Movie, ContentType::TVShow]),
                ),
            ]),
            title_url: String::from("http://127.0.0.1:1/scrape"),
            ratings_url: None,
            timeout_seconds: 30,
        },
    )
    .await;
    let user = login_as(&service, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/torrents/upload-info")
        .to_request();

    let upload_information = call_and_read_body_json::<UploadInformation, _>(&service, req).await;
    let plugin_source = upload_information
        .external_sources
        .iter()
        .find(|external_source| external_source.id == "example")
        .expect("the plugin source is missing from the upload information");

    assert_eq!(
        plugin_source.sources,
        BTreeMap::from([
            (String::from("Example"), vec![String::from("movie")]),
            (
                String::from("Other Example"),
                vec![String::from("movie"), String::from("tv_show")]
            ),
        ])
    );
    // a built in source accepts links from a single website, so the interface shows no tooltip
    let built_in_source = upload_information
        .external_sources
        .iter()
        .find(|external_source| external_source.id == "tmdb")
        .expect("the built in sources are missing from the upload information");
    assert_eq!(
        built_in_source.sources,
        BTreeMap::from([(
            String::from("TMDB"),
            vec![String::from("movie"), String::from("tv_show")]
        )])
    );
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_a_tmdb_show_url_is_refused_in_favor_of_a_season_url(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, user) = create_test_app_and_login(pool, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/external-sources/tmdb?url=https://www.themoviedb.org/tv/1399-game-of-thrones")
        .to_request();

    let error_response = call_and_read_body_json_with_status::<ErrorResponse, _>(
        &service,
        req,
        StatusCode::BAD_REQUEST,
    )
    .await;

    assert_eq!(
        error_response.error,
        "a title is a season and not a whole show, paste the url of a season instead"
    );
}

#[sqlx::test(fixtures("with_test_users", "with_test_tmdb_series"))]
async fn test_find_series_of_tmdb_show(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);

    for (tmdb_show_id, name, original_name, expected_series_id) in [
        // a season of the show is preferred over the name
        (2316, "The Office", "The Office", Some(1)),
        (2996, "The Office", "The Office", Some(2)),
        // same name, but the series holds another show
        (99999, "The Office", "The Office", None),
        (23, "The Office", "The Office", None),
        // no season links to TMDB yet
        (5, "Another name", "CLUTCH CARGO", Some(3)),
        (6, "Unknown", "Unknown", None),
    ] {
        let series = pool
            .find_series_of_tmdb_show(tmdb_show_id, name, original_name)
            .await
            .unwrap();
        assert_eq!(
            series.map(|series| series.id),
            expected_series_id,
            "{tmdb_show_id} {name}"
        );
    }
}

async fn create_test_app_with_igdb_games(
    pool: Arc<ConnectionPool>,
    games: serde_json::Value,
) -> (
    impl Service<Request, Response = ServiceResponse, Error = Error>,
    std::sync::mpsc::Receiver<String>,
) {
    let (arcadia, igdb_requests) = arcadia_with_igdb_games(pool, games).await;
    let service = test::init_service(
        App::new()
            .app_data(arcadia)
            .configure(arcadia_api::routes::init),
    )
    .await;
    (service, igdb_requests)
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_getting_data_from_igdb(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let games = serde_json::json!([{
        "id": 1,
        "name": "Some Game",
        "summary": "A game",
        // 1995-01-01
        "first_release_date": 788_918_400,
        "release_dates": [
            { "id": 1, "date": 788_918_400, "human": "1995" },
            { "id": 2, "date": 852_076_800, "human": "Jan 01, 1997" }
        ],
        "platforms": [58],
        "alternative_names": [
            { "id": 1, "name": "Some Alias" },
            { "id": 2, "name": "Some Alias" },
            { "id": 3, "name": "Some Game" }
        ],
        "cover": { "id": 1, "image_id": "co1" },
        "screenshots": [{ "id": 1, "image_id": "sc1" }],
        "genres": [
            { "id": 1, "name": "Role-playing (RPG)" },
            { "id": 2, "name": "Hack and slash/Beat 'em up" }
        ],
        "themes": [{ "id": 1, "name": "Science fiction" }],
        "videos": [
            { "id": 1, "name": "Launch Trailer", "video_id": "abc" },
            { "id": 2, "name": "Gameplay video", "video_id": "def" }
        ],
        "websites": [
            { "id": 1, "type": 13, "url": "https://store.steampowered.com/app/1" },
            { "id": 2, "type": 5, "url": "https://twitter.com/somegame" }
        ]
    }]);
    let (service, igdb_requests) = create_test_app_with_igdb_games(pool, games).await;
    let user = login_as(&service, TestUser::Standard).await;

    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri("/api/external-sources/igdb?url=https://www.igdb.com/games/some-game%3Futm=1")
        .to_request();
    let data = call_and_read_body_json::<serde_json::Value, _>(&service, req).await;

    let igdb_request = igdb_requests.try_recv().expect("IGDB was not queried");
    assert!(igdb_request.starts_with("POST /games "));
    assert!(igdb_request.contains("where slug = \"some-game\";"));

    let title_group = &data["title_group"];
    for (field, expected) in [
        ("name", serde_json::json!("Some Game")),
        ("name_aliases", serde_json::json!(["Some Alias"])),
        ("description", serde_json::json!("A game")),
        ("content_type", serde_json::json!("software")),
        ("category", serde_json::json!("Game")),
        ("platform", serde_json::json!("SNES")),
        ("original_release_date", serde_json::json!("1995-01-01")),
        (
            "original_release_date_only_year_known",
            serde_json::json!(true),
        ),
        (
            "covers",
            serde_json::json!(["https://images.igdb.com/igdb/image/upload/t_1080p/co1.jpg"]),
        ),
        (
            "screenshots",
            serde_json::json!(["https://images.igdb.com/igdb/image/upload/t_1080p/sc1.jpg"]),
        ),
        (
            "trailers",
            serde_json::json!(["https://www.youtube.com/watch?v=abc"]),
        ),
        (
            "external_links",
            serde_json::json!(["https://store.steampowered.com/app/1"]),
        ),
        (
            "tags",
            serde_json::json!([
                "role.playing",
                "hack.and.slash",
                "beat.'em.up",
                "science.fiction"
            ]),
        ),
    ] {
        assert_eq!(title_group[field], expected, "{field}");
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_the_platforms_of_an_igdb_game_share_a_master_group(pool: PgPool) {
    const GAME_URL: &str = "https://www.igdb.com/games/some-game";
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let game_on = |platforms: &[u64]| {
        serde_json::json!([{
            "id": 1,
            "name": "Some Game",
            "summary": "A game on several platforms",
            "first_release_date": 816_912_000,
            "platforms": platforms,
        }])
    };
    // the whole response, for its side effects
    async fn scrape(
        service: &impl Service<Request, Response = ServiceResponse, Error = Error>,
        token: &str,
    ) -> serde_json::Value {
        let req = test::TestRequest::get()
            .insert_header(auth_header(token))
            .uri(&format!("/api/external-sources/igdb?url={GAME_URL}"))
            .to_request();
        test::call_and_read_body_json(service, req).await
    }

    let (service, _igdb_requests) =
        create_test_app_with_igdb_games(Arc::clone(&pool), game_on(&[6, 19])).await;
    let user = login_as(&service, TestUser::Standard).await;

    let mut title_group_ids = Vec::new();
    let mut master_group_ids = Vec::new();
    for (platform, expected_existing_platforms) in [("SNES", None), ("Windows", Some("SNES"))] {
        let response = scrape(&service, &user.token).await;
        let message = response["side_effects"][0]["message"].as_str();
        assert_eq!(
            message.map(|message| message.contains("for: SNES.")),
            expected_existing_platforms.map(|_| true),
            "{message:?}"
        );

        let mut form = response["data"]["title_group"].clone();
        form["platform"] = serde_json::json!(platform);
        let req = test::TestRequest::post()
            .insert_header(auth_header(&user.token))
            .uri("/api/title-groups")
            .set_json(&form)
            .to_request();
        let title_group = call_and_read_body_json_with_status::<serde_json::Value, _>(
            &service,
            req,
            StatusCode::CREATED,
        )
        .await;
        assert_eq!(
            title_group["master_group_external_links"],
            serde_json::json!([GAME_URL])
        );
        assert_eq!(title_group["external_links"], serde_json::json!([]));
        title_group_ids.push(title_group["id"].clone());
        master_group_ids.push(title_group["master_group_id"].clone());
    }
    assert!(master_group_ids[0].is_number());
    assert_eq!(master_group_ids[0], master_group_ids[1]);

    // both are found by the link of their master group
    let req = test::TestRequest::get()
        .insert_header(auth_header(&user.token))
        .uri(&format!(
            "/api/search/torrents/lite?title_group_name={GAME_URL}&page=1&page_size=10&order_by_column=torrent_created_at&order_by_direction=desc&title_group_include_empty_groups=true"
        ))
        .to_request();
    let results = call_and_read_body_json::<serde_json::Value, _>(&service, req).await;
    assert_eq!(results["total_items"], 2);

    // the only platform of the game is already there
    let (service, _igdb_requests) =
        create_test_app_with_igdb_games(Arc::clone(&pool), game_on(&[19])).await;
    let data = &scrape(&service, &user.token).await["data"];
    assert_eq!(data["existing_title_group_id"], title_group_ids[0]);
    assert!(data["title_group"].is_null());

    // only software has master groups
    let mut form = serde_json::json!({
        "name": "Some Soundtrack", "name_aliases": [], "description": "The music of the game",
        "original_language": null, "country_from": null, "covers": [], "external_links": [],
        "trailers": [], "category": "Soundtrack", "content_type": "music", "tags": [],
        "tagline": null, "platform": null, "original_release_date": "1995-11-21",
        "original_release_date_only_year_known": false, "affiliated_artists": [],
        "series_id": null, "screenshots": []
    });
    form["master_group_id"] = master_group_ids[0].clone();
    let req = test::TestRequest::post()
        .insert_header(auth_header(&user.token))
        .uri("/api/title-groups")
        .set_json(&form)
        .to_request();
    let title_group = call_and_read_body_json_with_status::<serde_json::Value, _>(
        &service,
        req,
        StatusCode::CREATED,
    )
    .await;
    assert!(title_group["master_group_id"].is_null());
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_igdb_errors(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (service, _igdb_requests) =
        create_test_app_with_igdb_games(pool, serde_json::json!([])).await;
    let user = login_as(&service, TestUser::Standard).await;

    for (url, expected_status) in [
        (
            "https://www.igdb.com/games/unknown-game",
            StatusCode::NOT_FOUND,
        ),
        (
            "https://www.igdb.com/companies/nintendo",
            StatusCode::BAD_REQUEST,
        ),
        (
            "https://example.com/?u=igdb.com/games/some-game",
            StatusCode::BAD_REQUEST,
        ),
    ] {
        let req = test::TestRequest::get()
            .insert_header(auth_header(&user.token))
            .uri(&format!("/api/external-sources/igdb?url={url}"))
            .to_request();
        assert_eq!(
            test::call_service(&service, req).await.status(),
            expected_status,
            "{url}"
        );
    }
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_igdb_platforms_and_incomplete_dates(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));

    for (platforms, human_date, expected_platform, expected_only_year_known) in [
        // the Super Famicom is the SNES
        (vec![19, 58], "Nov 21, 1995", Some("SNES"), false),
        (vec![19, 6], "Nov 1995", None, true),
        // 30 is the Sega 32X, which arcadia does not have
        (vec![19, 30], "Q4 1995", None, true),
        (vec![30], "1995", None, true),
        (vec![], "Nov 21, 1995", None, false),
    ] {
        let games = serde_json::json!([{
            "id": 1,
            "name": "Some Game",
            "platforms": platforms,
            "first_release_date": 816_912_000,
            "release_dates": [{ "id": 1, "date": 816_912_000, "human": human_date }]
        }]);
        let (service, _igdb_requests) =
            create_test_app_with_igdb_games(Arc::clone(&pool), games).await;
        let user = login_as(&service, TestUser::Standard).await;

        let req = test::TestRequest::get()
            .insert_header(auth_header(&user.token))
            .uri("/api/external-sources/igdb?url=https://www.igdb.com/games/some-game")
            .to_request();
        let data = call_and_read_body_json::<serde_json::Value, _>(&service, req).await;

        let title_group = &data["title_group"];
        assert_eq!(
            title_group["platform"].as_str(),
            expected_platform,
            "{platforms:?}"
        );
        assert_eq!(
            title_group["original_release_date_only_year_known"], expected_only_year_known,
            "{human_date}"
        );
    }
}

/// The requests to IGDB must go through the proxy when there is one.
#[actix_web::test]
async fn test_igdb_requests_go_through_the_given_http_client() {
    let mut config = Config::load().api;
    config.igdb_client_id = Some(String::from("id"));
    config.igdb_client_secret = Some(String::from("secret"));

    let (proxy_url, proxy_requests) = spawn_http_server("502 Bad Gateway", String::new());
    let client = build_igdb_client(&config, build_http_client(Some(&proxy_url)))
        .expect("the credentials are set");
    assert!(client.find_game("some-game", &["name"]).await.is_err());
    let proxy_request = proxy_requests.try_recv().expect("the proxy was not used");
    assert!(proxy_request.starts_with("CONNECT id.twitch.tv:443 "));

    config.igdb_client_secret = None;
    assert!(build_igdb_client(&config, build_http_client(None)).is_none());
}
