use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{artist::AffiliatedArtistLite, series::SeriesLite, title_group::TitleGroupHeader};

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ArchiveContainer {
    pub id: i32,
    pub name: String,
    /// in bytes
    pub max_size: i64,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ArchivedTorrent {
    pub torrent_id: i32,
    pub title_group: TitleGroupHeader,
    pub series: Option<SeriesLite>,
    pub affiliated_artists: Vec<AffiliatedArtistLite>,
    /// hex encoded
    pub info_hash: String,
    pub size: i64,
    pub seeders: i64,
    /// whether the owner of the container is currently seeding the torrent
    pub seeding: bool,
    #[schema(value_type = String, format = DateTime)]
    pub assigned_at: DateTime<Utc>,
}

/// What an archivist's agent keeps in its torrent client for this container
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ArchiveContainerWithTorrents {
    pub container: ArchiveContainer,
    pub torrents: Vec<ArchivedTorrent>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserCreatedArchiveContainer {
    pub name: String,
    /// in bytes
    pub max_size: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EditedArchiveContainer {
    pub id: i32,
    pub name: String,
    /// in bytes
    pub max_size: i64,
}
