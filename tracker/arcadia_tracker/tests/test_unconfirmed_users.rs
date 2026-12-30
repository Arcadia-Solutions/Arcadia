mod common;

use arcadia_shared::tracker::models::user::Passkey;
use sqlx::PgPool;

#[sqlx::test(fixtures("with_test_user", "with_unconfirmed_users"))]
async fn test_only_unconfirmed_users_who_never_logged_in_are_left_out(pool: PgPool) {
    let tracker = common::create_test_tracker(pool, common::test_config()).await;
    let passkey2id = tracker.passkey2id.read();

    for (passkey, is_accepted) in [
        ("d2037c66dd3e13044e0d2f9b891c3837", true), // confirmed, never logged in
        ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa30", false),
        ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa31", true),
    ] {
        let passkey: Passkey = passkey.parse().unwrap();
        assert_eq!(passkey2id.contains_key(&passkey), is_accepted, "{passkey}");
    }
}
