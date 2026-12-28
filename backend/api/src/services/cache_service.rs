use arcadia_common::error::Result;
use parking_lot::Mutex;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

struct CachedSectionState<T> {
    /// replaced by an invalidation, so that a rebuild that read the database before it does not
    /// bring back outdated data
    generation: u64,
    value: Option<(Arc<T>, Instant)>,
}

pub struct CachedSection<T> {
    state: Mutex<CachedSectionState<T>>,
    /// held during a rebuild, so that the requests arriving in the meantime don't all run the same
    /// query
    rebuild: tokio::sync::Mutex<()>,
}

impl<T> Default for CachedSection<T> {
    fn default() -> Self {
        Self {
            state: Mutex::new(CachedSectionState {
                generation: 0,
                value: None,
            }),
            rebuild: tokio::sync::Mutex::new(()),
        }
    }
}

impl<T> CachedSection<T> {
    /// The cached value, and whether it is expired
    fn find(&self, cache_duration: Duration) -> Option<(Arc<T>, bool)> {
        self.state
            .lock()
            .value
            .as_ref()
            .map(|(value, cached_at)| (Arc::clone(value), cached_at.elapsed() >= cache_duration))
    }

    /// While a value is rebuilt, the other requests get the expired one. They only wait for the
    /// rebuild when there is none, on the first visit or after an invalidation.
    pub async fn find_or_rebuild(
        &self,
        cache_duration: Duration,
        query: impl Future<Output = Result<T>>,
    ) -> Result<Arc<T>> {
        let _rebuild = match self.find(cache_duration) {
            Some((value, false)) => return Ok(value),
            Some((expired_value, true)) => match self.rebuild.try_lock() {
                Ok(rebuild) => rebuild,
                Err(_) => return Ok(expired_value),
            },
            None => self.rebuild.lock().await,
        };
        // it may have been rebuilt right before the lock was acquired
        if let Some((value, false)) = self.find(cache_duration) {
            return Ok(value);
        }

        let generation = self.state.lock().generation;
        let value = Arc::new(query.await?);
        let mut state = self.state.lock();
        if state.generation == generation {
            state.value = Some((Arc::clone(&value), Instant::now()));
        }
        Ok(value)
    }

    /// Called after a change to something listed in the section, the next visit rebuilds it
    pub fn invalidate(&self) {
        let mut state = self.state.lock();
        state.generation += 1;
        state.value = None;
    }
}
