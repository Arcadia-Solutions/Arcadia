use std::future::Future;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio_cron_scheduler::{Job, JobScheduler, JobSchedulerError};

use arcadia_shared::telemetry::{PeriodicTaskInstruments, instrument_periodic_task};
use arcadia_storage::{connection_pool::ConnectionPool, redis::RedisPool};

use crate::config::{PeriodicTasksConfig, formula_to_sql};

use super::bonus_points::update_seedtime_and_bonus_points;
use super::inactive_users::ban_inactive_users;
use super::seeding_size::update_user_torrent_stats;
use super::user_badges::evaluate_user_badges;
use super::user_classes::process_user_class_changes;

static INSTRUMENTS: OnceLock<PeriodicTaskInstruments> = OnceLock::new();

fn instruments() -> &'static PeriodicTaskInstruments {
    INSTRUMENTS
        .get_or_init(|| PeriodicTaskInstruments::register("arcadia.backend", "periodic_task"))
}

/// A job running `task` every `interval_seconds`, instrumented under `task_name`.
pub fn repeated_job<Task, TaskFuture, TaskError>(
    pool: &Arc<ConnectionPool>,
    interval_seconds: u64,
    task_name: &'static str,
    task: Task,
) -> Result<Job, JobSchedulerError>
where
    Task: Fn(Arc<ConnectionPool>) -> TaskFuture + Send + Sync + 'static,
    TaskFuture: Future<Output = Result<u64, TaskError>> + Send + 'static,
    TaskError: std::fmt::Display + 'static,
{
    let pool = Arc::clone(pool);
    Job::new_repeated_async(
        Duration::from_secs(interval_seconds),
        move |_job_id, _job_scheduler| {
            let task_future = task(Arc::clone(&pool));
            Box::pin(instrument_periodic_task(
                instruments(),
                task_name,
                move || task_future,
            ))
        },
    )
}

/// A job running `task` on the cron `schedule` (with seconds, in UTC), instrumented under
/// `task_name`.
pub fn cron_job<Task, TaskFuture, TaskError>(
    schedule: &str,
    task_name: &'static str,
    task: Task,
) -> Result<Job, JobSchedulerError>
where
    Task: Fn() -> TaskFuture + Send + Sync + 'static,
    TaskFuture: Future<Output = Result<u64, TaskError>> + Send + 'static,
    TaskError: std::fmt::Display + 'static,
{
    Job::new_async(schedule, move |_job_id, _job_scheduler| {
        let task_future = task();
        Box::pin(instrument_periodic_task(
            instruments(),
            task_name,
            move || task_future,
        ))
    })
}

/// The pools and the configuration are the ones of the service running the tasks.
pub async fn run_periodic_tasks(
    pool: Arc<ConnectionPool>,
    redis_pool: Arc<RedisPool>,
    config: PeriodicTasksConfig,
) -> Result<JobScheduler, Box<dyn std::error::Error>> {
    let scheduler = JobScheduler::new().await?;
    let _ = instruments();

    scheduler
        .add(repeated_job(
            &pool,
            config.user_class_changes_seconds,
            "user_class_changes",
            process_user_class_changes,
        )?)
        .await?;

    let seedtime_and_bonus_points_interval_seconds =
        config.seedtime_and_bonus_points_update_seconds;
    let bonus_formula_sql = formula_to_sql(&config.bonus_points_formula, "t.seeders")?;
    scheduler
        .add(repeated_job(
            &pool,
            seedtime_and_bonus_points_interval_seconds,
            "seedtime_and_bonus_points",
            move |pool| {
                update_seedtime_and_bonus_points(
                    pool,
                    seedtime_and_bonus_points_interval_seconds,
                    bonus_formula_sql.clone(),
                )
            },
        )?)
        .await?;

    scheduler
        .add(repeated_job(
            &pool,
            config.user_torrent_stats_update_seconds,
            "user_torrent_stats",
            update_user_torrent_stats,
        )?)
        .await?;

    scheduler
        .add(repeated_job(
            &pool,
            config.inactive_user_ban_seconds,
            "inactive_user_ban",
            move |pool| ban_inactive_users(pool, Arc::clone(&redis_pool)),
        )?)
        .await?;

    scheduler
        .add(repeated_job(
            &pool,
            config.expired_warnings_seconds,
            "expired_warnings",
            |pool| async move { pool.clear_expired_warnings().await },
        )?)
        .await?;

    // torrent-level peers (seeders, leechers, times_completed) are updated by the tracker itself,
    // this only aggregates them up to the artist level
    scheduler
        .add(repeated_job(
            &pool,
            config.artist_peer_stats_update_seconds,
            "artist_peer_stats",
            |pool| async move { pool.update_artist_peer_stats().await },
        )?)
        .await?;

    scheduler
        .add(repeated_job(
            &pool,
            config.user_badges_evaluation_seconds,
            "user_badges_evaluation",
            evaluate_user_badges,
        )?)
        .await?;

    let announce_errors_retention_seconds = config.announce_errors_retention_seconds as i64;
    scheduler
        .add(repeated_job(
            &pool,
            config.announce_errors_cleanup_seconds,
            "announce_errors_cleanup",
            move |pool| async move {
                pool.remove_resolved_and_stale_announce_errors(announce_errors_retention_seconds)
                    .await
            },
        )?)
        .await?;

    scheduler
        .add(repeated_job(
            &pool,
            config.reseed_request_cleanup_seconds,
            "reseed_request_cleanup",
            |pool| async move { pool.remove_resolved_reseed_requests().await },
        )?)
        .await?;

    let archive_maximum_seeders = config.archive_maximum_seeders;
    let archive_release_seeders = config.archive_release_seeders;
    let archive_seeders_last_announce_seconds = config.archive_seeders_last_announce_seconds;
    if archive_release_seeders <= archive_maximum_seeders {
        return Err("archive_release_seeders must be above archive_maximum_seeders".into());
    }
    // a run reads the space left of the containers before assigning, so two overlapping runs
    // could overfill them: a run starting while the previous one is still going is skipped
    let archive_update_running = Arc::new(AtomicBool::new(false));
    scheduler
        .add(repeated_job(
            &pool,
            config.archive_update_seconds,
            "archive_update",
            move |pool| {
                let running = Arc::clone(&archive_update_running);
                async move {
                    if running.swap(true, Ordering::AcqRel) {
                        return Ok(0);
                    }
                    let result = async {
                        // released first, so the space they free can be filled in the same run
                        let released_amount = pool
                            .release_archived_torrents(
                                archive_release_seeders,
                                archive_seeders_last_announce_seconds,
                            )
                            .await?;
                        let assigned_amount = pool
                            .assign_torrents_to_archive_containers(
                                archive_maximum_seeders,
                                archive_seeders_last_announce_seconds,
                            )
                            .await?;
                        Ok::<u64, arcadia_common::error::Error>(released_amount + assigned_amount)
                    }
                    .await;
                    running.store(false, Ordering::Release);
                    result
                }
            },
        )?)
        .await?;

    scheduler.start().await?;

    Ok(scheduler)
}
