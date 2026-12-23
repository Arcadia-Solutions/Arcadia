use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use utoipa::ToSchema;

use crate::models::user::UserSearchFilter;

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Gift {
    pub id: i64,
    #[schema(value_type = String, format = DateTime)]
    pub sent_at: DateTime<Utc>,
    pub message: String,
    pub sender_id: i32,
    pub receiver_id: i32,
    pub bonus_points: i64,
    pub freeleech_tokens: i32,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserCreatedGift {
    pub message: String,
    pub receiver_id: i32,
    pub bonus_points: i64,
    pub freeleech_tokens: i32,
}

/// A gift to send to every user matching the search filter. The amounts are what each of them
/// receives.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MassGiftRequest {
    #[serde(flatten)]
    pub filter: UserSearchFilter,
    pub message: String,
    pub bonus_points: i64,
    pub freeleech_tokens: i32,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MassGiftResult {
    pub gifts_sent: i64,
}
