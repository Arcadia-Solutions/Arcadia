use crate::services::cache_service::CachedSection;
use actix_web::HttpRequest;
use arcadia_common::error::{Error, Result};
use arcadia_storage::models::top::{MostSnatched, TopPeriod, TopQuery};
use serde::de::DeserializeOwned;
use std::{sync::Arc, time::Duration};

/// The top title groups or artists of each period, without tags filter. Only their ids and snatches
/// are cached, so that the changes to these title groups and artists are displayed right away.
pub struct TopCache<Id> {
    last_day: CachedSection<Vec<MostSnatched<Id>>>,
    last_week: CachedSection<Vec<MostSnatched<Id>>>,
    last_month: CachedSection<Vec<MostSnatched<Id>>>,
    last_year: CachedSection<Vec<MostSnatched<Id>>>,
    all_time: CachedSection<Vec<MostSnatched<Id>>>,
}

impl<Id> Default for TopCache<Id> {
    fn default() -> Self {
        Self {
            last_day: CachedSection::default(),
            last_week: CachedSection::default(),
            last_month: CachedSection::default(),
            last_year: CachedSection::default(),
            all_time: CachedSection::default(),
        }
    }
}

impl<Id> TopCache<Id> {
    /// `most_snatched_query` is always run when the top is filtered by tags, which is not cached
    pub async fn find_or_rebuild(
        &self,
        query: &TopQuery,
        cache_seconds: u64,
        most_snatched_query: impl Future<Output = Result<Vec<MostSnatched<Id>>>>,
    ) -> Result<Arc<Vec<MostSnatched<Id>>>> {
        if !query.tags.is_empty() {
            return Ok(Arc::new(most_snatched_query.await?));
        }

        let section = match query.period {
            TopPeriod::LastDay => &self.last_day,
            TopPeriod::LastWeek => &self.last_week,
            TopPeriod::LastMonth => &self.last_month,
            TopPeriod::LastYear => &self.last_year,
            TopPeriod::AllTime => &self.all_time,
        };
        section
            .find_or_rebuild(Duration::from_secs(cache_seconds), most_snatched_query)
            .await
    }
}

/// The extractor of actix can't read the list of tags
pub fn parse_top_query<Query: DeserializeOwned>(request: &HttpRequest) -> Result<Query> {
    serde_qs::from_str(request.query_string())
        .map_err(|error| Error::InvalidTopQuery(error.to_string()))
}
