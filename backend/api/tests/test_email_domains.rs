use crate::common::{
    TestUser, authenticated_request, create_test_app_with_config, login_as, register_request,
    spawn_http_server,
};
use actix_web::{
    http::{Method, StatusCode},
    test::call_service,
};
use arcadia_api::{
    Arcadia,
    config::{Config, SmtpConfig},
    services::email_domain_service::{refresh_email_blacklists, validate_email_domain},
};
use arcadia_storage::connection_pool::ConnectionPool;
use serde_json::json;
use sqlx::PgPool;
use std::{collections::HashSet, sync::Arc};

async fn arcadia_with_config(pool: PgPool, config: Config) -> Arcadia {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let settings = pool.get_arcadia_settings().await.unwrap();
    Arcadia::new(pool, config, settings).await.unwrap()
}

#[sqlx::test(fixtures("with_test_users"))]
async fn test_blacklisted_email_domains_are_refused(pool: PgPool) {
    let pool = Arc::new(ConnectionPool::with_pg_pool(pool));
    let current_email = pool.find_user_with_id(100).await.unwrap().email;
    let (_, current_domain) = current_email.split_once('@').unwrap();
    let mut config = Config::load();
    config.smtp = SmtpConfig::default();
    config.email_blacklist = vec!["mailinator.com".into(), current_domain.into()];
    let service = create_test_app_with_config(pool, config).await;

    for (email, status) in [
        ("newcomer@mailinator.com", StatusCode::BAD_REQUEST),
        ("newcomer@random.Mailinator.com", StatusCode::BAD_REQUEST),
        ("newcomer@notmailinator.com", StatusCode::CREATED),
    ] {
        let response = call_service(&service, register_request(email)).await;
        assert_eq!(response.status(), status, "{email}");
    }

    // a user whose current email became blacklisted can still edit the rest of their profile
    let user = login_as(&service, TestUser::Standard).await;
    for (email, status) in [
        ("user@mailinator.com", StatusCode::BAD_REQUEST),
        (current_email.as_str(), StatusCode::OK),
    ] {
        let body = json!({
            "avatar": null,
            "email": email,
            "description": "",
            "current_password": "test_password",
        });
        let request = authenticated_request(Method::PUT, "/api/users", &user.token, Some(body));
        let response = call_service(&service, request).await;
        assert_eq!(response.status(), status, "{email}");
    }
}

#[sqlx::test]
async fn test_only_whitelisted_email_domains_are_accepted(pool: PgPool) {
    let mut config = Config::load();
    config.email_whitelist = vec!["Example.edu".into()];
    let arc = arcadia_with_config(pool, config).await;

    assert!(validate_email_domain(&arc, "user@example.edu").is_ok());
    assert!(validate_email_domain(&arc, "user@students.example.edu").is_ok());
    assert!(validate_email_domain(&arc, "user@example.com").is_err());
}

#[sqlx::test]
async fn test_email_blacklist_of_a_failing_provider_is_kept(pool: PgPool) {
    let (provider_url, _) = spawn_http_server("200 OK", "mailinator.com\nYopmail.com\n".into());
    let (failing_provider_url, failing_provider_requests) =
        spawn_http_server("500 Internal Server Error", "".into());
    let mut config = Config::load();
    config.email_blacklist_providers = vec![failing_provider_url.clone(), provider_url];
    let arc = arcadia_with_config(pool, config).await;
    arc.email_provider_blacklists.lock().insert(
        failing_provider_url,
        HashSet::from(["guerrillamail.com".into()]),
    );
    assert!(validate_email_domain(&arc, "user@yopmail.com").is_ok());

    refresh_email_blacklists(&arc).await;

    assert!(failing_provider_requests.try_recv().is_ok());
    assert!(validate_email_domain(&arc, "user@yopmail.com").is_err());
    assert!(validate_email_domain(&arc, "user@guerrillamail.com").is_err());
    assert!(validate_email_domain(&arc, "user@example.com").is_ok());
}
