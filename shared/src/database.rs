use crate::config::DatabaseConfig;
use sqlx::postgres::PgConnectOptions;

impl DatabaseConfig {
    /// Connection options given to sqlx, not built from a url as the credentials can contain
    /// characters reserved in urls.
    pub fn connect_options(&self) -> PgConnectOptions {
        PgConnectOptions::new()
            .host(&self.host)
            .port(self.port)
            .username(&self.user)
            .password(&self.password)
            .database(&self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connect_options_accept_credentials_with_reserved_url_characters() {
        let options = DatabaseConfig {
            host: "db".into(),
            port: 5433,
            user: "us@er".into(),
            password: "p@ss/w#rd:%41".into(),
            name: "arc/adia".into(),
            max_connections: 1,
            acquire_timeout_seconds: 1,
        }
        .connect_options();

        assert_eq!(options.get_host(), "db");
        assert_eq!(options.get_port(), 5433);
        assert_eq!(options.get_username(), "us@er");
        assert_eq!(options.get_database(), Some("arc/adia"));
    }
}
