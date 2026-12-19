use arcadia_storage::connection_pool::ConnectionPool;
use sqlx::PgPool;

#[sqlx::test]
async fn test_run_migrations_keeps_a_modified_initial_migration(pool: PgPool) {
    // a database created before the first release, from an earlier initial migration
    sqlx::query("UPDATE _sqlx_migrations SET checksum = '\\x00' WHERE version = 20250312215600")
        .execute(&pool)
        .await
        .unwrap();

    ConnectionPool::with_pg_pool(pool)
        .run_migrations()
        .await
        .unwrap();
}
