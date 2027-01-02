use actix_http::Request;
use actix_web::{
    App, Error,
    body::MessageBody,
    dev::{Service, ServiceResponse},
    http::{
        Method, StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue, TryIntoHeaderPair},
    },
    test, web,
};
use arcadia_api::{
    Arcadia,
    config::{Config, ExternalSourcePlugin, ExternalSourceWebsite, RateLimitsConfig, SmtpConfig},
    handlers::external_db::get_igdb_data::IgdbClient,
};
use arcadia_storage::models::{title_group::ContentType, user::Login};
use arcadia_storage::{
    connection_pool::{ConnectionPool, TrackerConfig},
    models::user::{LoginResponse, User},
};
use serde::{Deserialize, de::DeserializeOwned};
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct Profile {
    pub user: User,
}

/// Emails are disabled, even when the local configuration holds an smtp server.
pub async fn create_test_app(
    pool: Arc<ConnectionPool>,
) -> impl Service<Request, Response = ServiceResponse, Error = Error> {
    let mut config = Config::load();
    config.smtp = SmtpConfig::default();
    create_test_app_with_config(pool, config).await
}

/// The test requests carry no peer address, so the address of an anonymous client can only come
/// from a header. Every test request of the tests using this sets `X-Forwarded-For`.
pub async fn create_test_app_with_rate_limits(
    pool: Arc<ConnectionPool>,
    rate_limits: RateLimitsConfig,
) -> impl Service<Request, Response = ServiceResponse, Error = Error> {
    let mut config = Config::load();
    config.api.reverse_proxy_client_ip_header_name = Some("X-Forwarded-For".to_owned());
    config.rate_limits = Some(rate_limits);
    create_test_app_with_config(pool, config).await
}

/// Nothing listens on the port of the smtp server, so sending an email fails right away.
pub fn config_with_emails_enabled() -> Config {
    let mut config = Config::load();
    config.smtp = SmtpConfig {
        host: Some("127.0.0.1".into()),
        port: Some(1),
        username: Some("username".into()),
        password: Some("password".into()),
        from_email: Some("noreply@testdomain.com".into()),
        from_name: Some("Arcadia".into()),
    };
    config
}

// For tests needing configuration the test config file does not provide.
pub async fn create_test_app_with_config(
    pool: Arc<ConnectionPool>,
    config: Config,
) -> impl Service<Request, Response = ServiceResponse, Error = Error> {
    // Load settings from database for tests
    let settings = pool
        .get_arcadia_settings()
        .await
        .expect("failed to load arcadia settings from database");

    let arc = Arcadia::new(pool, config, settings)
        .await
        .expect("failed to create the app state");

    // TODO: CORS?
    test::init_service(
        App::new()
            .app_data(web::Data::new(arc))
            .configure(arcadia_api::routes::init),
    )
    .await
}

pub enum TestUser {
    // Requires the "with_test_users" fixture.
    Standard,
    EditArtist,
    EditSeries,
    EditTitleGroupComment,
    CreateCssSheet,
    EditCssSheet,
    CreateForumCategory,
    EditForumCategory,
    CreateForumSubCategory,
    EditForumSubCategory,
    EditForumThread,
    EditForumPost,
    DeleteForumCategory,
    DeleteForumSubCategory,
    DeleteForumThread,
    DeleteForumPost,
    ForumCategoryFlow,
    ForumSubCategoryFlow,
    CreateUserClass,
    EditUserClass,
    DeleteUserClass,
    SetAndViewUserPermissions,
    LockUserClass,
    ChangeUserClass,
    EditArcadiaSettings,
    CreateDonation,
    EditDonation,
    DeleteDonation,
    SearchDonation,
    SearchUsers,
    SearchUsersWithPermissions,
    SendMassPmWithPermissions,
    WarnBanUser,
    SearchUnauthorizedAccess,
    DeleteArtist,
    SetTorrentStaffChecked,
    SearchUserEditChangeLogs,
    EditEditionGroup,
    EditCollage,
    DeleteCollage,
    DeleteCollageEntry,
    DeleteTitleGroup,
    ViewTorrentPeersAndActivities,
    EditTorrentUpDownFactors,
    StaffPm,
    DeleteTorrentReport,
    RemoveTitleGroupFromSeries,
    ManageTitleGroupTags,
    MergeTitleGroup,
    DeleteEditionGroup,
    MoveTorrentToOtherEditionGroup,
    ViewStatsDetails,
    DeleteUserEditChangeLog,
    LinkSimilarWikiArticles,
    GenerateResetPasswordToken,
    DisableUserTwoFactorAuthentication,
    CreateUserBadge,
    DeleteUserBadge,
    EditUserBadge,
    ViewInvisibleUserBadges,
    AwardUserBadge,
    RevokeUserBadge,
    ReadAllConversationsThirdParty,
    ReadAllConversationsMember,
    ManageSiteHighlights,
    ManageRelatedForumThread,
    EditTorrent,
    EditTorrentAndTrumpable,
    LinkSimilarTitleGroup,
    UnlinkSimilarTitleGroup,
    SendMassPm,
    DeleteTitleGroupComment,
    DeleteTorrentRequestComment,
    DeleteTorrentRequest,
    SeeParanoiaHiddenUserInfo,
    SeeForeignBonusPointsLogs,
    ReactToContent,
    ViewForeignInvitations,
    ViewForeignHitAndRuns,
    WriteUserStaffNote,
    EditUserStaffNotes,
    ViewForeignUserStaffNotes,
    RequestReseed,
    ViewRegistrationIps,
    ManageAdventCalendars,
    EditTitleGroup,
    ManageUnfilledRequests,
    DeleteTitleGroupRating,
}

impl TestUser {
    pub fn get_login_payload(&self) -> Login {
        let username = match self {
            TestUser::Standard => "user_basic",
            TestUser::EditArtist => "user_edit_art",
            TestUser::EditSeries => "user_edit_ser",
            TestUser::EditTitleGroupComment => "user_edit_tgc",
            TestUser::CreateCssSheet => "user_css_crt",
            TestUser::EditCssSheet => "user_css_edit",
            TestUser::CreateForumCategory => "user_cat_crt",
            TestUser::EditForumCategory => "user_cat_edit",
            TestUser::CreateForumSubCategory => "user_sub_crt",
            TestUser::EditForumSubCategory => "user_sub_edit",
            TestUser::EditForumThread => "user_thr_edit",
            TestUser::EditForumPost => "user_post_edit",
            TestUser::DeleteForumCategory => "user_cat_del",
            TestUser::DeleteForumSubCategory => "user_sub_del",
            TestUser::DeleteForumThread => "user_thr_del",
            TestUser::DeleteForumPost => "user_post_del",
            TestUser::ForumCategoryFlow => "user_cat_flow",
            TestUser::ForumSubCategoryFlow => "user_sub_flow",
            TestUser::CreateUserClass => "user_cls_crt",
            TestUser::EditUserClass => "user_cls_edit",
            TestUser::DeleteUserClass => "user_cls_del",
            TestUser::SetAndViewUserPermissions => "user_perm_edit",
            TestUser::LockUserClass => "user_lock_cls",
            TestUser::ChangeUserClass => "user_cls_chg",
            TestUser::EditArcadiaSettings => "user_arc_set",
            TestUser::CreateDonation => "user_don_crt",
            TestUser::EditDonation => "user_don_edit",
            TestUser::DeleteDonation => "user_don_del",
            TestUser::SearchDonation => "user_don_srch",
            TestUser::SearchUsers => "user_usr_srch",
            TestUser::SearchUsersWithPermissions => "user_usr_perm",
            TestUser::SendMassPmWithPermissions => "user_mass_perm",
            TestUser::WarnBanUser => "user_warn_ban",
            TestUser::SearchUnauthorizedAccess => "user_unauth",
            TestUser::DeleteArtist => "user_art_del",
            TestUser::SetTorrentStaffChecked => "user_tor_stfc",
            TestUser::SearchUserEditChangeLogs => "user_edit_log",
            TestUser::EditEditionGroup => "user_edit_eg",
            TestUser::EditCollage => "user_col_edit",
            TestUser::DeleteCollage => "user_col_del",
            TestUser::DeleteCollageEntry => "user_ce_del",
            TestUser::DeleteTitleGroup => "user_tg_del",
            TestUser::ViewTorrentPeersAndActivities => "user_view_peers",
            TestUser::EditTorrentUpDownFactors => "user_tor_fact",
            TestUser::StaffPm => "user_staff_pm",
            TestUser::DeleteTorrentReport => "user_tr_del",
            TestUser::RemoveTitleGroupFromSeries => "user_rm_tg_ser",
            TestUser::ManageTitleGroupTags => "user_tag_manage",
            TestUser::MergeTitleGroup => "user_tg_merge",
            TestUser::DeleteEditionGroup => "user_eg_del",
            TestUser::MoveTorrentToOtherEditionGroup => "user_tor_move",
            TestUser::ViewStatsDetails => "user_view_stats",
            TestUser::DeleteUserEditChangeLog => "user_del_edlog",
            TestUser::LinkSimilarWikiArticles => "user_link_wiki",
            TestUser::GenerateResetPasswordToken => "user_pwd_chg",
            TestUser::DisableUserTwoFactorAuthentication => "user_2fa_off",
            TestUser::CreateUserBadge => "user_badge_crt",
            TestUser::DeleteUserBadge => "user_badge_del",
            TestUser::EditUserBadge => "user_badge_edt",
            TestUser::ViewInvisibleUserBadges => "user_badge_view",
            TestUser::AwardUserBadge => "user_badge_awd",
            TestUser::RevokeUserBadge => "user_badge_rev",
            TestUser::ReadAllConversationsThirdParty => "user_ra_third",
            TestUser::ReadAllConversationsMember => "user_ra_membr",
            TestUser::ManageSiteHighlights => "user_site_high",
            TestUser::ManageRelatedForumThread => "user_rel_thr",
            TestUser::EditTorrent => "user_edit_tor",
            TestUser::EditTorrentAndTrumpable => "user_edit_trump",
            TestUser::LinkSimilarTitleGroup => "user_lnk_sim_tg",
            TestUser::UnlinkSimilarTitleGroup => "user_rm_sim_tg",
            TestUser::SendMassPm => "user_mass_pm",
            TestUser::DeleteTitleGroupComment => "user_del_tgc",
            TestUser::DeleteTorrentRequestComment => "user_del_trc",
            TestUser::DeleteTorrentRequest => "user_del_tr",
            TestUser::SeeParanoiaHiddenUserInfo => "user_paranoia",
            TestUser::SeeForeignBonusPointsLogs => "user_foreign_bp",
            TestUser::ReactToContent => "user_reactor",
            TestUser::ViewForeignInvitations => "user_frgn_inv",
            TestUser::ViewForeignHitAndRuns => "user_frgn_har",
            TestUser::WriteUserStaffNote => "user_wr_note",
            TestUser::EditUserStaffNotes => "user_ed_notes",
            TestUser::ViewForeignUserStaffNotes => "user_frgn_notes",
            TestUser::RequestReseed => "user_reseed",
            TestUser::ViewRegistrationIps => "user_reg_ips",
            TestUser::ManageAdventCalendars => "user_advent_cal",
            TestUser::EditTitleGroup => "user_tg_edit",
            TestUser::ManageUnfilledRequests => "user_unfill",
            TestUser::DeleteTitleGroupRating => "user_del_tgr",
        };

        Login {
            username: username.into(),
            password: "test_password".into(),
            remember_me: true,
            two_factor_authentication: None,
        }
    }
}

// Requires "with_test_users" fixture.
pub async fn create_test_app_and_login(
    pool: Arc<ConnectionPool>,
    test_user: TestUser,
) -> (
    impl Service<Request, Response = ServiceResponse, Error = Error>,
    LoginResponse,
) {
    let service = create_test_app(pool).await;
    let user = login_as(&service, test_user).await;
    (service, user)
}

// Requires "with_test_users" fixture. Logs an additional user in on an existing service.
pub async fn login_as<S>(service: &S, test_user: TestUser) -> LoginResponse
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let req = test::TestRequest::post()
        .uri("/api/auth/login")
        .set_json(test_user.get_login_payload())
        .to_request();

    let user = call_and_read_body_json::<LoginResponse, _>(service, req).await;

    assert!(!user.token.is_empty());
    assert!(!user.refresh_token.is_empty());

    user
}

pub fn authenticated_request(
    method: Method,
    uri: &str,
    token: &str,
    body: Option<serde_json::Value>,
) -> Request {
    let request = test::TestRequest::default()
        .method(method)
        .uri(uri)
        .insert_header(auth_header(token));
    match body {
        Some(body) => request.set_json(body).to_request(),
        None => request.to_request(),
    }
}

pub async fn build_test_torrent_upload_request(token: &str, release_group: &str) -> Request {
    let torrent_data = bytes::Bytes::from_static(include_bytes!(
        "data/debian-12.10.0-i386-netinst.iso.torrent"
    ));
    build_torrent_upload_request(token, release_group, torrent_data, &[]).await
}

pub async fn build_torrent_upload_request(
    token: &str,
    release_group: &str,
    torrent_data: bytes::Bytes,
    logs: &[&str],
) -> Request {
    build_torrent_upload_request_with_fields(token, release_group, torrent_data, logs, &[]).await
}

/// `replaced_fields` replaces the value of the given fields, `None` omits the field
pub async fn build_torrent_upload_request_with_fields(
    token: &str,
    release_group: &str,
    torrent_data: bytes::Bytes,
    logs: &[&str],
    replaced_fields: &[(&str, Option<&str>)],
) -> Request {
    use actix_multipart_rfc7578::client::multipart;

    let mut form = multipart::Form::default();

    for (name, default_value) in [
        ("release_name", "test release name"),
        ("release_group", release_group),
        ("description", "This is a test description"),
        ("uploaded_as_anonymous", "true"),
        ("mediainfo", "test mediainfo"),
        ("trumpable", " "),
        ("languages", "English"),
        ("container", "MKV"),
        ("edition_group_id", "1"),
        ("duration", "3600"),
        ("audio_codec", "flac"),
        ("audio_bitrate", "1200"),
        ("audio_channels", "5.1"),
        ("audio_bitrate_sampling", "256"),
        ("video_codec", "h264"),
        ("features", "DV,HDR"),
        ("subtitle_languages", "English,French"),
        ("video_resolution", "1080p"),
        ("extras", ""),
        ("bonus_points_snatch_cost", "0"),
    ] {
        let value = replaced_fields
            .iter()
            .find(|(replaced_name, _)| *replaced_name == name)
            .map_or(Some(default_value), |(_, value)| *value);
        if let Some(value) = value {
            form.add_text(name, value);
        }
    }
    for log in logs {
        form.add_text("logs", log.to_string());
    }

    form.add_reader_file(
        "torrent_file",
        std::io::Cursor::new(torrent_data),
        "torrent_file.torrent",
    );

    let content_type = form.content_type();

    let payload = actix_web::body::to_bytes(multipart::Body::from(form))
        .await
        .unwrap();

    test::TestRequest::post()
        .uri("/api/torrents")
        .insert_header(auth_header(token))
        .insert_header(("Content-Type", content_type))
        .set_payload(payload)
        .to_request()
}

pub fn auth_header(token: &str) -> impl TryIntoHeaderPair {
    (AUTHORIZATION, format!("Bearer {}", token))
}

pub async fn read_body_json_data<T: DeserializeOwned, B: MessageBody>(
    resp: ServiceResponse<B>,
) -> T {
    let body = test::read_body(resp).await;
    let wrapper: serde_json::Value = serde_json::from_slice(&body).expect("valid JSON response");
    serde_json::from_value(wrapper.get("data").cloned().unwrap_or_default())
        .expect("valid data field in response wrapper")
}

pub async fn read_body_bencode<T: DeserializeOwned, B: MessageBody>(
    resp: ServiceResponse<B>,
) -> Result<T, serde_bencode::Error> {
    let body = test::read_body(resp).await;
    serde_bencode::from_bytes(&body)
}

pub async fn call_and_read_body_json_with_status<T, S>(
    service: &S,
    req: Request,
    status_code: StatusCode,
) -> T
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
    T: DeserializeOwned,
{
    let resp = test::call_service(&service, req).await;

    assert_eq!(
        resp.status(),
        status_code,
        "expected HTTP status {}, got {}",
        status_code,
        resp.status()
    );

    let content_type = resp.headers().get(CONTENT_TYPE);

    assert_eq!(
        content_type,
        Some(&HeaderValue::from_static("application/json")),
        "expected Content-Type: application/json, got {content_type:?}"
    );

    let body = test::read_body(resp).await;
    let wrapper: serde_json::Value = serde_json::from_slice(&body).expect("valid JSON response");

    if status_code.is_success() {
        serde_json::from_value(wrapper.get("data").cloned().unwrap_or_default())
            .expect("valid data field in response wrapper")
    } else {
        serde_json::from_value(wrapper).expect("valid JSON error response")
    }
}

#[inline]
pub async fn call_and_read_body_json<T, S>(service: &S, req: Request) -> T
where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
    T: DeserializeOwned,
{
    call_and_read_body_json_with_status(service, req, StatusCode::OK).await
}

/// Spawns a fake HTTP server answering every request with the given status line and JSON body.
/// Returns its base URL, and a receiver getting the raw text of every request it answered.
pub fn spawn_http_server(
    status: &'static str,
    body: String,
) -> (String, std::sync::mpsc::Receiver<String>) {
    use std::io::{Read, Write};

    let listener =
        std::net::TcpListener::bind("127.0.0.1:0").expect("failed to bind the fake server");
    let address = listener.local_addr().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut request = Vec::new();
            let mut buffer = [0u8; 4096];
            // read the whole request, so the answer is not sent before the body is consumed
            let mut request_length = None;
            while request_length.is_none_or(|length| request.len() < length) {
                let read = stream.read(&mut buffer).unwrap_or(0);
                if read == 0 {
                    break;
                }
                request.extend_from_slice(buffer.get(..read).unwrap_or_default());
                if request_length.is_none() {
                    request_length = request
                        .windows(4)
                        .position(|window| window == b"\r\n\r\n")
                        .map(|header_end| {
                            let headers = String::from_utf8_lossy(
                                request.get(..header_end).unwrap_or_default(),
                            );
                            let content_length = headers
                                .lines()
                                .filter_map(|line| line.split_once(':'))
                                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                                .and_then(|(_, value)| value.trim().parse::<usize>().ok())
                                .unwrap_or(0);
                            header_end + 4 + content_length
                        });
                }
            }
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            // recorded before answering, so the client never gets the answer before it is recorded
            let _ = sender.send(String::from_utf8_lossy(&request).into_owned());
            let _ = stream.write_all(response.as_bytes());
        }
    });

    (format!("http://{address}"), receiver)
}

#[derive(Debug, PartialEq)]
pub struct TrackerRequest {
    pub method: String,
    pub path: String,
    pub api_key: Option<String>,
    /// `Null` when the request has no body.
    pub body: serde_json::Value,
}

/// A local HTTP server recording the requests the backend sends to the tracker.
pub struct FakeTracker(std::sync::mpsc::Receiver<String>);

impl FakeTracker {
    pub const API_KEY: &str = "fake_tracker_api_key";

    /// The requests received since the previous call, oldest first.
    pub fn take_requests(&self) -> Vec<TrackerRequest> {
        self.0
            .try_iter()
            .map(|request| {
                let (head, body) = request.split_once("\r\n\r\n").expect("complete request");
                let mut request_line = head.split(' ').map(str::to_owned);
                TrackerRequest {
                    method: request_line.next().expect("request method"),
                    path: request_line.next().expect("request path"),
                    api_key: head
                        .lines()
                        .filter_map(|line| line.split_once(':'))
                        .find(|(name, _)| name.eq_ignore_ascii_case("x-api-key"))
                        .map(|(_, value)| value.trim().to_owned()),
                    body: if body.is_empty() {
                        serde_json::Value::Null
                    } else {
                        serde_json::from_str(body).expect("valid JSON body")
                    },
                }
            })
            .collect()
    }
}

pub fn pool_with_tracker_url(pool: PgPool, url: &str) -> Arc<ConnectionPool> {
    let mut pool = ConnectionPool::with_pg_pool(pool);
    pool.tracker_config = TrackerConfig {
        url_internal: url.parse().expect("valid tracker url"),
        api_key: FakeTracker::API_KEY.to_owned(),
    };
    Arc::new(pool)
}

pub fn pool_with_fake_tracker(pool: PgPool) -> (Arc<ConnectionPool>, FakeTracker) {
    let (url, requests) = spawn_http_server("200 OK", String::new());
    (pool_with_tracker_url(pool, &url), FakeTracker(requests))
}

pub fn website(content_types: Vec<ContentType>) -> ExternalSourceWebsite {
    ExternalSourceWebsite {
        content_types,
        domain: String::from("example.com"),
        icon: String::from("https://example.com/icon.svg"),
        rating_scale: None,
    }
}

/// The plugins are loaded from the configuration file at startup, tests declare them by hand instead.
pub async fn arcadia_with_plugin(
    pool: Arc<ConnectionPool>,
    plugin: ExternalSourcePlugin,
) -> web::Data<Arcadia> {
    let mut config = Config::load();
    config.scrapers = vec![plugin];
    let settings = pool
        .get_arcadia_settings()
        .await
        .expect("failed to load arcadia settings from database");

    web::Data::new(
        Arcadia::new(pool, config, settings)
            .await
            .expect("failed to create the app state"),
    )
}

/// The IGDB client talks to local servers, answering every query with the given games. Also returns
/// the requests received by the fake IGDB.
pub async fn arcadia_with_igdb_games(
    pool: Arc<ConnectionPool>,
    games: serde_json::Value,
) -> (web::Data<Arcadia>, std::sync::mpsc::Receiver<String>) {
    let (token_url, _) = spawn_http_server(
        "200 OK",
        serde_json::json!({ "access_token": "token", "expires_in": 5_000_000 }).to_string(),
    );
    let (api_url, igdb_requests) = spawn_http_server("200 OK", games.to_string());

    let settings = pool
        .get_arcadia_settings()
        .await
        .expect("failed to load arcadia settings from database");
    let mut arcadia = Arcadia::new(pool, Config::load(), settings)
        .await
        .expect("failed to create the app state");
    arcadia.igdb_client = Some(IgdbClient::new(igdb_rs::Client::with_base_urls(
        "id", "secret", api_url, token_url,
    )));
    (web::Data::new(arcadia), igdb_requests)
}

/// Checks that the request is refused with the expected error, or succeeds when there is none
pub async fn assert_validation<S>(
    service: &S,
    request: Request,
    success: StatusCode,
    expected_error: Option<&str>,
) where
    S: Service<Request, Response = ServiceResponse, Error = Error>,
{
    let response = test::call_service(service, request).await;
    let status = response.status();
    let body: serde_json::Value = test::read_body_json(response).await;
    match expected_error {
        Some(error) => {
            assert_eq!(body, serde_json::json!({ "error": error }));
            assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
        }
        None => assert_eq!(status, success, "{body}"),
    }
}
