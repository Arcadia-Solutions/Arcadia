use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, types::Json};
use strum::Display;
use utoipa::{IntoParams, ToSchema};

use crate::models::common::OrderByDirection;
use crate::models::user::{UserLite, UserLiteAvatar};
use crate::models::user_application::UserApplication;

#[derive(Debug, Serialize, Deserialize, FromRow, Default, ToSchema)]
pub struct Invitation {
    pub id: i64,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Local>,
    #[schema(value_type = String, format = DateTime)]
    pub expires_at: DateTime<Local>,
    pub message: String,
    pub inviter_notes: Option<String>,
    pub invitation_key: String,
    pub sender_id: i32,
    pub receiver_email: String,
    pub receiver_id: Option<i32>,
    pub user_application_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SentInvitation {
    pub message: String,
    pub inviter_notes: Option<String>,
    pub receiver_email: String,
    pub user_application_id: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Display)]
pub enum InvitationSearchOrderByColumn {
    #[serde(rename = "created_at")]
    #[strum(serialize = "created_at")]
    CreatedAt,
    #[serde(rename = "receiver_username")]
    #[strum(serialize = "receiver_username")]
    ReceiverUsername,
    #[serde(rename = "receiver_email")]
    #[strum(serialize = "receiver_email")]
    ReceiverEmail,
    #[serde(rename = "inviter_username")]
    #[strum(serialize = "inviter_username")]
    InviterUsername,
    #[serde(rename = "inviter_notes")]
    #[strum(serialize = "inviter_notes")]
    InviterNotes,
    #[serde(rename = "expires_at")]
    #[strum(serialize = "expires_at")]
    ExpiresAt,
}

#[derive(Debug, Deserialize, ToSchema, IntoParams)]
pub struct SearchSentInvitationsQuery {
    pub receiver_username: Option<String>,
    pub inviter_notes: String,
    pub page: u32,
    pub page_size: u32,
    pub order_by_column: InvitationSearchOrderByColumn,
    pub order_by_direction: OrderByDirection,
    pub show_foreign_invitations: bool,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Default, ToSchema)]
pub struct InvitationHierarchy {
    pub id: i64,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Local>,
    #[schema(value_type = String, format = DateTime)]
    pub expires_at: DateTime<Local>,
    pub message: String,
    pub inviter_notes: Option<String>,
    pub invitation_key: String,
    pub sender_id: i32,
    pub sender: Option<UserLiteAvatar>,
    pub receiver_email: String,
    pub receiver: Option<UserLiteAvatar>,
    pub user_application_id: Option<i64>,
}

/// the invitation through which a user joined, as shown on their profile
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct InviteInfo {
    pub id: i64,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Local>,
    #[schema(value_type = String, format = DateTime)]
    pub expires_at: DateTime<Local>,
    pub sender: UserLite,
    pub message: String,
    pub inviter_notes: Option<String>,
    pub receiver_email: String,
    #[schema(value_type = Option<UserApplication>)]
    pub user_application: Option<Json<UserApplication>>,
}
