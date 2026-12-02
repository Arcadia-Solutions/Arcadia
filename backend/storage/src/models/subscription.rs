use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use strum::Display;
use utoipa::{IntoParams, ToSchema};

use crate::models::{common::OrderByDirection, title_group::TitleGroupHierarchyLite};

#[derive(Debug, Deserialize, Serialize, ToSchema, IntoParams)]
pub struct SearchSubscriptionsQuery {
    pub page: u32,
    pub page_size: u32,
    pub order_by_column: SubscriptionOrderByColumn,
    pub order_by_direction: OrderByDirection,
}

/// `name` is the name or title of the subscribed item
#[derive(Debug, Deserialize, Serialize, ToSchema, Display)]
pub enum SubscriptionOrderByColumn {
    #[serde(rename = "name")]
    #[strum(serialize = "name")]
    Name,
    #[serde(rename = "subscribed_at")]
    #[strum(serialize = "subscribed_at")]
    SubscribedAt,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ForumSubCategorySubscription {
    pub id: i32,
    pub name: String,
    #[schema(value_type = String, format = DateTime)]
    pub subscribed_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ForumThreadSubscription {
    pub id: i64,
    pub forum_sub_category_id: i32,
    pub name: String,
    #[schema(value_type = String, format = DateTime)]
    pub subscribed_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ArtistSubscription {
    pub id: i64,
    pub name: String,
    pub aliases: Vec<String>,
    pub pictures: Vec<String>,
    #[schema(value_type = String, format = DateTime)]
    pub subscribed_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct CollageSubscription {
    pub id: i64,
    pub name: String,
    pub cover: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub subscribed_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct TitleGroupSubscription {
    #[serde(flatten)]
    pub title_group: TitleGroupHierarchyLite,
    #[schema(value_type = String, format = DateTime)]
    pub subscribed_at: DateTime<Utc>,
}
