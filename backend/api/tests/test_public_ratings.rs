use crate::common::{arcadia_with_igdb_games, arcadia_with_plugin, spawn_http_server, website};
use arcadia_api::{
    Arcadia,
    config::ExternalSourcePlugin,
    handlers::scrapers::ScrapedPublicRating,
    services::public_rating_service::{
        PublicRatingsFetchSummary, create_public_ratings_to_fetch, fetch_all_due_public_ratings,
        refetch_public_ratings, save_scraped_public_rating,
    },
};
use arcadia_storage::{connection_pool::ConnectionPool, models::title_group::ContentType};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::{collections::BTreeMap, sync::Arc};

const TITLE_GROUP_ID: i32 = 1;

/// A plugin collecting the ratings of the links on the given domains, at `plugin_url`.
async fn arcadia_with_rating_plugin(
    pool: Arc<ConnectionPool>,
    domains: &[&str],
    plugin_url: &str,
) -> actix_web::web::Data<Arcadia> {
    let sources = domains
        .iter()
        .map(|domain| {
            let mut website = website(vec![ContentType::Music]);
            website.domain = domain.to_string();
            website.rating_scale = Some(String::from("/ 10"));
            (domain.to_string(), website)
        })
        .collect::<BTreeMap<_, _>>();
    arcadia_with_plugin(
        pool,
        ExternalSourcePlugin {
            id: String::from("example"),
            placeholder: String::from("Example url"),
            sources,
            title_url: format!("{plugin_url}/scrape"),
            ratings_url: Some(format!("{plugin_url}/ratings")),
            timeout_seconds: 30,
        },
    )
    .await
}

/// Asks a plugin answering `answer`, and accepting the links of the given domains, for the ratings
/// of the links of the title group (on musicbrainz.org and www.discogs.com, neither is a TMDB one).
/// Returns what the fetch did, the stored ratings and the requests the plugin received.
async fn fetch_ratings_from_plugin(
    pool: Arc<ConnectionPool>,
    domains: &[&str],
    answer: Value,
) -> (PublicRatingsFetchSummary, Value, Vec<String>) {
    let (plugin_url, requests) = spawn_http_server("200 OK", answer.to_string());
    let arc = arcadia_with_rating_plugin(Arc::clone(&pool), domains, &plugin_url).await;
    let title_group = pool.find_title_group(TITLE_GROUP_ID).await.unwrap();

    let created_ratings_amount = create_public_ratings_to_fetch(&arc, &title_group.external_links)
        .await
        .unwrap();
    let summary = fetch_all_due_public_ratings(&arc, None).await.unwrap();
    assert_eq!(summary.asked, created_ratings_amount);
    // asked for again only after `public_ratings_retry_seconds`
    assert_eq!(
        fetch_all_due_public_ratings(&arc, None).await.unwrap(),
        PublicRatingsFetchSummary::default()
    );

    let title_group = pool.find_title_group(TITLE_GROUP_ID).await.unwrap();
    (
        summary,
        title_group.public_ratings,
        requests.try_iter().collect(),
    )
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_the_rating_a_plugin_answers_with_is_stored(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (summary, public_ratings, requests) = fetch_ratings_from_plugin(
        Arc::clone(&pool),
        &["musicbrainz.org", "discogs.com"],
        json!({"status": "rated", "rating": 8.2, "votes": 1234}),
    )
    .await;

    // discogs.com also accepts the links of www.discogs.com
    assert_eq!((summary.asked, summary.added, summary.updated), (2, 2, 0));
    assert_eq!(public_ratings.as_array().unwrap().len(), 2);
    // title group lists show the same ratings as the title group page
    let title_groups = pool.find_empty_title_groups(None, None).await.unwrap();
    assert_eq!(title_groups[0].public_ratings, public_ratings);
    assert_eq!(public_ratings[0]["rating"], 8.2);
    assert_eq!(public_ratings[0]["votes"], 1234);
    // never collected nor asked about before, so the plugin is only given the release date
    assert!(requests.iter().all(|request| {
        request.starts_with("GET /ratings?url=https")
            && !request.contains("last_collected_at")
            && !request.contains("last_asked_at")
            && request.contains("original_release_date=1962-01-01")
    }));
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_a_plugin_is_only_asked_about_the_links_of_its_websites(pool: PgPool) {
    let (summary, _, requests) = fetch_ratings_from_plugin(
        Arc::new(ConnectionPool::with_pg_pool(pool)),
        &["musicbrainz.org", "example.com"],
        json!({"status": "retry_later"}),
    )
    .await;

    assert_eq!(summary.asked, 1);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains("musicbrainz.org"));
}

#[test]
fn test_a_plugin_only_collects_the_ratings_of_its_websites_with_a_rating_scale() {
    let mut rated_website = website(vec![ContentType::Music]);
    rated_website.domain = String::from("musicbrainz.org");
    rated_website.rating_scale = Some(String::from("/ 10"));
    let mut unrated_website = website(vec![ContentType::Music]);
    unrated_website.domain = String::from("discogs.com");
    let plugin = ExternalSourcePlugin {
        id: String::from("example"),
        placeholder: String::from("Example url"),
        sources: BTreeMap::from([
            (String::from("MusicBrainz"), rated_website),
            (String::from("Discogs"), unrated_website),
        ]),
        title_url: String::from("http://plugin/scrape"),
        ratings_url: Some(String::from("http://plugin/ratings")),
        timeout_seconds: 30,
    };

    assert!(plugin.collects_rating_of("https://musicbrainz.org/release/1"));
    assert!(!plugin.collects_rating_of("https://www.discogs.com/release/1"));
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_nothing_is_stored_when_a_plugin_retries_later(pool: PgPool) {
    let (summary, public_ratings, _) = fetch_ratings_from_plugin(
        Arc::new(ConnectionPool::with_pg_pool(pool)),
        &["musicbrainz.org", "discogs.com"],
        json!({"status": "retry_later"}),
    )
    .await;

    assert_eq!(public_ratings, json!([]));
    assert_eq!(summary.unchanged, 2);
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_the_ratings_a_plugin_does_not_support_are_deleted(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (summary, _, _) = fetch_ratings_from_plugin(
        Arc::clone(&pool),
        &["musicbrainz.org", "discogs.com"],
        json!({"status": "unsupported"}),
    )
    .await;
    assert_eq!(summary.deleted, 2);

    // a deleted rating is created again, the existing ones are left untouched
    let title_group = pool.find_title_group(TITLE_GROUP_ID).await.unwrap();
    let links = title_group.external_links;
    let providers = vec![String::from("example"); links.len()];
    let created_ratings_amount = pool
        .create_public_ratings_to_fetch(&links, &providers)
        .await
        .unwrap();
    assert_eq!(created_ratings_amount, 2);
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_a_scraped_rating_is_kept_until_a_title_group_lists_its_link(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let arc = arcadia_with_rating_plugin(
        Arc::clone(&pool),
        &["musicbrainz.org", "discogs.com", "example.com"],
        "http://localhost",
    )
    .await;
    let listed_link = pool
        .find_title_group(TITLE_GROUP_ID)
        .await
        .unwrap()
        .external_links[0]
        .clone();
    for external_link in [
        listed_link.clone(),
        String::from("https://example.com/not-uploaded-yet"),
        // not collected by the plugin, so not saved
        String::from("https://unknown.org/release/1"),
    ] {
        let scraped_rating = ScrapedPublicRating {
            external_link,
            rating: 7.5,
            votes: 10,
        };
        save_scraped_public_rating(&arc, "example", &scraped_rating).await;
    }

    let public_ratings = pool
        .find_title_group(TITLE_GROUP_ID)
        .await
        .unwrap()
        .public_ratings;
    assert_eq!(public_ratings.as_array().unwrap().len(), 1);
    assert_eq!(public_ratings[0]["external_link"], listed_link.as_str());

    // kept during the grace period, then deleted as no title group lists its link
    assert_eq!(pool.delete_unlisted_public_ratings(60.0).await.unwrap(), 0);
    assert_eq!(pool.delete_unlisted_public_ratings(-60.0).await.unwrap(), 1);
}

#[sqlx::test]
async fn test_a_link_listed_twice_gets_one_rating(pool: PgPool) {
    let pool = ConnectionPool::with_pg_pool(pool);
    let links = vec![String::from("https://example.com/some-game"); 2];
    let providers = vec![String::from("some_plugin"); 2];
    let created_ratings_amount = pool
        .create_public_ratings_to_fetch(&links, &providers)
        .await
        .unwrap();
    assert_eq!(created_ratings_amount, 1);
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_the_ratings_of_a_replaced_provider_are_reassigned(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let links = pool
        .find_title_group(TITLE_GROUP_ID)
        .await
        .unwrap()
        .external_links;
    let removed_providers = vec![String::from("removed_plugin"); links.len()];
    pool.create_public_ratings_to_fetch(&links, &removed_providers)
        .await
        .unwrap();

    let (summary, public_ratings, _) = fetch_ratings_from_plugin(
        Arc::clone(&pool),
        &["musicbrainz.org", "discogs.com"],
        json!({"status": "rated", "rating": 8.2, "votes": 1234}),
    )
    .await;

    assert_eq!(summary.asked, 2);
    assert_eq!(public_ratings.as_array().unwrap().len(), 2);
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_a_manual_refetch_asks_again_right_away(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (plugin_url, requests) = spawn_http_server(
        "200 OK",
        json!({"status": "rated", "rating": 8.2, "votes": 1234}).to_string(),
    );
    let arc = arcadia_with_rating_plugin(
        Arc::clone(&pool),
        &["musicbrainz.org", "discogs.com"],
        &plugin_url,
    )
    .await;
    let links = pool
        .find_title_group(TITLE_GROUP_ID)
        .await
        .unwrap()
        .external_links;
    create_public_ratings_to_fetch(&arc, &links).await.unwrap();
    fetch_all_due_public_ratings(&arc, None).await.unwrap();
    let periodic_requests: Vec<String> = requests.try_iter().collect();
    assert!(!periodic_requests.is_empty());
    assert!(
        periodic_requests
            .iter()
            .all(|request| !request.contains("manual_fetch"))
    );

    let unprovided_link = "https://example.com/title".to_string();
    assert!(
        refetch_public_ratings(&arc, &[links[0].clone(), unprovided_link])
            .await
            .is_err()
    );
    assert_eq!(requests.try_iter().count(), 0);

    refetch_public_ratings(&arc, &links[..1]).await.unwrap();

    let requests: Vec<String> = requests.try_iter().collect();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains("manual_fetch=true"));
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_the_failure_of_the_plugin_is_counted_and_returned_by_a_manual_refetch(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (plugin_url, _) = spawn_http_server(
        "503 Service Unavailable",
        json!({"error": "musicbrainz.org is down"}).to_string(),
    );
    let arc =
        arcadia_with_rating_plugin(Arc::clone(&pool), &["musicbrainz.org"], &plugin_url).await;
    let links = pool
        .find_title_group(TITLE_GROUP_ID)
        .await
        .unwrap()
        .external_links;
    let link = links
        .iter()
        .find(|link| link.contains("musicbrainz.org"))
        .unwrap();

    create_public_ratings_to_fetch(&arc, std::slice::from_ref(link))
        .await
        .unwrap();
    let summary = fetch_all_due_public_ratings(&arc, None).await.unwrap();
    assert_eq!((summary.asked, summary.failed), (1, 1));

    let failures = refetch_public_ratings(&arc, std::slice::from_ref(link))
        .await
        .unwrap();
    assert_eq!(failures.len(), 1);
    assert_eq!(&failures[0].external_link, link);
    assert_eq!(failures[0].error, "musicbrainz.org is down");
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_the_rating_of_a_master_group_link_is_shared_by_its_title_groups(pool: PgPool) {
    const LINK: &str = "https://example.com/games/some-game";
    let pg_pool = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let (plugin_url, _requests) = spawn_http_server(
        "200 OK",
        json!({ "status": "rated", "rating": 8.5, "votes": 120 }).to_string(),
    );
    let arc = arcadia_with_rating_plugin(Arc::clone(&pool), &["example.com"], &plugin_url).await;
    let master_group_id: i32 = sqlx::query_scalar(
        "INSERT INTO master_groups (name, external_links, created_by_id) VALUES ('Some Game', ARRAY[$1], 100) RETURNING id",
    )
    .bind(LINK)
    .fetch_one(&pg_pool)
    .await
    .unwrap();

    // no title group uses the link yet
    create_public_ratings_to_fetch(&arc, &[LINK.to_string()])
        .await
        .unwrap();
    let summary = fetch_all_due_public_ratings(&arc, None).await.unwrap();
    assert_eq!(summary.asked, 0);

    sqlx::query("UPDATE title_groups SET master_group_id = $1 WHERE id = $2")
        .bind(master_group_id)
        .bind(TITLE_GROUP_ID)
        .execute(&pg_pool)
        .await
        .unwrap();
    assert!(
        pool.find_all_title_groups_external_links()
            .await
            .unwrap()
            .contains(&LINK.to_string())
    );
    let summary = fetch_all_due_public_ratings(&arc, None).await.unwrap();
    assert_eq!((summary.asked, summary.added), (1, 1));

    assert_eq!(pool.delete_unlisted_public_ratings(0.0).await.unwrap(), 0);
    let title_group = pool.find_title_group(TITLE_GROUP_ID).await.unwrap();
    assert_eq!(title_group.public_ratings[0]["external_link"], LINK);
    assert_eq!(title_group.public_ratings[0]["rating"], 8.5);

    sqlx::query("UPDATE title_groups SET master_group_id = NULL")
        .execute(&pg_pool)
        .await
        .unwrap();
    assert_eq!(pool.delete_unlisted_public_ratings(0.0).await.unwrap(), 1);
}

#[sqlx::test(fixtures("with_test_users", "with_test_title_group"))]
async fn test_the_user_rating_of_igdb_is_collected(pool: PgPool) {
    const RATED_GAME: &str = "https://www.igdb.com/games/some-game";
    let pg_pool = pool.clone();
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let links = [
        RATED_GAME.to_string(),
        String::from("https://www.igdb.com/companies/some-company"),
    ];
    sqlx::query("UPDATE title_groups SET external_links = $1 WHERE id = $2")
        .bind(&links)
        .bind(TITLE_GROUP_ID)
        .execute(&pg_pool)
        .await
        .unwrap();

    let (arc, _) = arcadia_with_igdb_games(Arc::clone(&pool), json!([{ "id": 1 }])).await;
    // only the links of games have a rating
    assert_eq!(
        create_public_ratings_to_fetch(&arc, &links).await.unwrap(),
        1
    );
    let summary = fetch_all_due_public_ratings(&arc, None).await.unwrap();
    assert_eq!((summary.asked, summary.unchanged), (1, 1), "unrated game");

    let (arc, requests) = arcadia_with_igdb_games(
        Arc::clone(&pool),
        json!([{ "id": 1, "rating": 87.5, "rating_count": 120, "aggregated_rating": 91.0 }]),
    )
    .await;
    assert!(
        refetch_public_ratings(&arc, &links[..1])
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        requests
            .try_recv()
            .unwrap()
            .contains("where slug = \"some-game\";")
    );
    let stored_rating: (String, f64, i64) = sqlx::query_as(
        "SELECT provider, rating, votes FROM public_ratings WHERE external_link = $1",
    )
    .bind(RATED_GAME)
    .fetch_one(&pg_pool)
    .await
    .unwrap();
    assert_eq!(stored_rating, (String::from("igdb"), 87.5, 120));
}
