use crate::tracker::models::user::Passkey;
use indexmap::IndexMap;
use std::ops::{Deref, DerefMut};

#[derive(Debug)]
pub struct Map(pub IndexMap<Passkey, u32>);

impl Deref for Map {
    type Target = IndexMap<Passkey, u32>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Map {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Debug)]
pub struct DBImportPasskey2Id {
    pub id: i32,
    pub passkey: Passkey,
}

impl Map {
    pub async fn from_database(db: &sqlx::PgPool) -> sqlx::Result<Self> {
        let rows = sqlx::query_as!(
            DBImportPasskey2Id,
            r#"
                    SELECT
                        id,
                        passkey as "passkey: Passkey"
                    FROM users
                    WHERE banned = FALSE
                      -- users who neither confirmed their email nor logged in are left out
                      AND (email_confirmed OR last_seen > created_at)
                "#
        )
        .fetch_all(db)
        .await?;

        let mut map: Map = Map(IndexMap::with_capacity(rows.len()));
        for r in rows {
            map.insert(r.passkey, r.id as u32);
        }

        Ok(map)
    }
}
