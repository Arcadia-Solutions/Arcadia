use crate::models::{common::OrderByDirection, user::UserLite};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use strum::Display;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct WikiArticle {
    pub id: i64,
    pub title: String,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    pub created_by_id: i32,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
    pub updated_by_id: i32,
    pub body: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct WikiArticleHierarchy {
    pub id: i64,
    pub title: String,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    pub created_by: UserLite,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
    pub updated_by: UserLite,
    pub body: String,
    pub similar_wiki_articles: Vec<SimilarWikiArticle>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SimilarWikiArticle {
    pub id: i64,
    pub title: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserCreatedWikiArticle {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct EditedWikiArticle {
    pub id: i64,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Deserialize, ToSchema, IntoParams)]
pub struct SearchWikiQuery {
    pub search_string: String,
    pub title_only: bool,
    pub page: u32,
    pub page_size: u32,
    pub order_by_column: WikiSearchOrderByColumn,
    pub order_by_direction: OrderByDirection,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Display)]
pub enum WikiSearchOrderByColumn {
    #[serde(rename = "title")]
    #[strum(serialize = "title")]
    Title,
    #[serde(rename = "created_at")]
    #[strum(serialize = "created_at")]
    CreatedAt,
    #[serde(rename = "updated_at")]
    #[strum(serialize = "updated_at")]
    UpdatedAt,
}

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct WikiSearchResult {
    pub id: i64,
    pub title: String,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SimilarWikiArticlesLink {
    pub wiki_article_id_1: i64,
    pub wiki_article_id_2: i64,
}
