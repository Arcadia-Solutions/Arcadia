use chrono::{DateTime, Duration, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::title_group::TitleGroupHierarchyLite;

/// The periods end now, `last_day` is the last 24 hours
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TopPeriod {
    LastDay,
    LastWeek,
    LastMonth,
    LastYear,
    AllTime,
}

impl TopPeriod {
    /// `None` when the period has no bounds
    fn snatched_between(self) -> Option<SnatchedBetween> {
        let days = match self {
            Self::LastDay => 1,
            Self::LastWeek => 7,
            Self::LastMonth => 30,
            Self::LastYear => 365,
            Self::AllTime => return None,
        };
        let now = Utc::now();
        Some(SnatchedBetween {
            start: now - Duration::days(days),
            end: now,
        })
    }
}

/// `end` is excluded
#[derive(Debug, Clone, Copy)]
pub struct SnatchedBetween {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TagMatchMode {
    All,
    Any,
}

#[derive(Debug, Serialize, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TopQuery {
    pub period: TopPeriod,
    /// the tags of the title groups whose snatches are counted. Absent when they are not filtered by tags, as an empty list can't be written in a url
    #[serde(default)]
    pub tags: Vec<String>,
    pub tag_match_mode: TagMatchMode,
}

#[derive(Debug, Serialize, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TopOfCustomPeriodQuery {
    /// in UTC
    #[param(value_type = String, format = "date")]
    pub from: NaiveDate,
    /// in UTC, this day is part of the period
    #[param(value_type = String, format = "date")]
    pub to: NaiveDate,
    /// the tags of the title groups whose snatches are counted. Absent when they are not filtered by tags, as an empty list can't be written in a url
    #[serde(default)]
    pub tags: Vec<String>,
    pub tag_match_mode: TagMatchMode,
}

/// The snatches counted in a top
#[derive(Debug)]
pub struct TopFilter {
    /// `None` for all time
    pub snatched_between: Option<SnatchedBetween>,
    /// not filtered by tags when empty
    pub tags: Vec<String>,
    /// how many of `tags` a title group must have
    pub minimum_matching_tags: i64,
}

impl TopFilter {
    fn new(
        snatched_between: Option<SnatchedBetween>,
        tags: &[String],
        tag_match_mode: TagMatchMode,
    ) -> Self {
        let mut tags = tags.to_vec();
        tags.sort_unstable();
        tags.dedup();
        Self {
            snatched_between,
            minimum_matching_tags: match tag_match_mode {
                TagMatchMode::All => tags.len() as i64,
                TagMatchMode::Any => 1,
            },
            tags,
        }
    }
}

impl From<&TopQuery> for TopFilter {
    fn from(query: &TopQuery) -> Self {
        Self::new(
            query.period.snatched_between(),
            &query.tags,
            query.tag_match_mode,
        )
    }
}

impl From<&TopOfCustomPeriodQuery> for TopFilter {
    fn from(query: &TopOfCustomPeriodQuery) -> Self {
        let start_of_day = |date: NaiveDate| date.and_time(NaiveTime::MIN).and_utc();
        Self::new(
            Some(SnatchedBetween {
                start: start_of_day(query.from),
                end: start_of_day(query.to) + Duration::days(1),
            }),
            &query.tags,
            query.tag_match_mode,
        )
    }
}

/// The id of a title group or an artist, and its amount of snatches in the period of a top
#[derive(Debug, Clone, Copy)]
pub struct MostSnatched<Id> {
    pub id: Id,
    pub snatches: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TopTitleGroup {
    /// without its edition groups
    pub title_group: TitleGroupHierarchyLite,
    /// in the period of the top
    pub snatches: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TopArtist {
    pub id: i64,
    pub name: String,
    pub picture: Option<String>,
    /// in the period of the top
    pub snatches: i64,
}
