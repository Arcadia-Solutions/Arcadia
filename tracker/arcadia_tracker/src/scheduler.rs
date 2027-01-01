use actix_web::web::Data;
use arcadia_shared::telemetry::{PeriodicTaskInstruments, instrument_periodic_task};
use arcadia_shared::tracker::models::{
    Flushable,
    peer::{mark_peers_inactive_in_database, remove_peers_from_database},
    peer_update,
    torrent_update::{self, TorrentUpdate},
};
use chrono::{Duration, Utc};
use std::convert::Infallible;
use std::sync::OnceLock;
use tokio::{
    join,
    sync::oneshot,
    time::{Instant, Interval, MissedTickBehavior, interval_at},
};

use crate::Tracker;

static INSTRUMENTS: OnceLock<PeriodicTaskInstruments> = OnceLock::new();

fn instruments() -> &'static PeriodicTaskInstruments {
    INSTRUMENTS.get_or_init(|| PeriodicTaskInstruments::register("arcadia.tracker", "tracker_task"))
}

/// Ticks for the first time after one `period`, which is at least a millisecond as tokio panics on
/// an empty one.
fn interval(period: std::time::Duration) -> Interval {
    let period = period.max(std::time::Duration::from_millis(1));
    let mut interval = interval_at(Instant::now() + period, period);
    interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
    interval
}

/// Flushes the updates and reaps the peers periodically, until `stop` is received. The running
/// flush or reap is finished before returning.
pub async fn handle(arc: &Data<Tracker>, mut stop: oneshot::Receiver<()>) {
    let mut flush_interval = interval(std::time::Duration::from_millis(
        arc.flush_interval_milliseconds,
    ));
    let mut reap_interval = interval(std::time::Duration::from_secs(arc.peer_expiry_interval));
    let _ = instruments();

    loop {
        tokio::select! {
            biased;
            _ = &mut stop => return,
            // before the flush, which is always ready when it takes longer than its interval
            _ = reap_interval.tick() => {
                instrument_periodic_task::<_, _, Infallible>(instruments(), "reap", || async {
                    Ok(reap(arc).await)
                })
                .await;
            }
            _ = flush_interval.tick() => flush(arc).await,
        }
    }
}

pub async fn flush(arc: &Data<Tracker>) {
    join!(
        instrument_periodic_task::<_, _, Infallible>(
            instruments(),
            "flush_user_updates",
            || async { Ok(arc.user_updates.flush_to_database(&arc.pool).await) },
        ),
        instrument_periodic_task::<_, _, Infallible>(
            instruments(),
            "flush_torrent_updates",
            || async { Ok(arc.torrent_updates.flush_to_database(&arc.pool).await) },
        ),
        instrument_periodic_task::<_, _, Infallible>(
            instruments(),
            "flush_peer_updates",
            || async { Ok(arc.peer_updates.flush_to_database(&arc.pool).await) },
        ),
        instrument_periodic_task::<_, _, Infallible>(
            instruments(),
            "flush_announce_error_updates",
            || async {
                Ok(arc
                    .announce_error_updates
                    .flush_to_database(&arc.pool)
                    .await)
            },
        )
    );
}

/// Remove peers that have not announced for some time
#[expect(
    clippy::unwrap_used,
    reason = "the peer ttls come from the config and are small"
)]
pub async fn reap(arc: &Data<Tracker>) -> u64 {
    let ttl = Duration::seconds(arc.active_peer_ttl.try_into().unwrap());
    let active_cutoff = Utc::now().checked_sub_signed(ttl).unwrap();
    let ttl = Duration::seconds(arc.inactive_peer_ttl.try_into().unwrap());
    let inactive_cutoff = Utc::now().checked_sub_signed(ttl).unwrap();
    let mut all_removed_peers: Vec<peer_update::Index> = Vec::new();
    let mut all_inactivated_peers: Vec<peer_update::Index> = Vec::new();

    for (torrent_id, torrent) in arc.torrents.lock().iter_mut() {
        let mut seeder_delta: i32 = 0;
        let mut leecher_delta: i32 = 0;

        // If a peer is marked as inactive and it has not announced for
        // more than inactive_peer_ttl, then it is permanently deleted.
        // Until then it is kept, so that its next announce is counted from
        // its previous one.
        let torrent_removed_peers = torrent
            .peers
            .extract_if(.., |_, peer| {
                !peer.is_active && peer.updated_at < inactive_cutoff
            })
            .map(|(index, _)| index)
            .collect::<Vec<arcadia_shared::tracker::models::peer::Index>>();
        all_removed_peers.extend(
            torrent_removed_peers
                .into_iter()
                .map(|index| peer_update::Index {
                    torrent_id: *torrent_id,
                    peer_id: index.peer_id,
                    user_id: index.user_id,
                })
                .collect::<Vec<peer_update::Index>>(),
        );

        for (index, peer) in torrent.peers.iter_mut() {
            // Peers get marked as inactive if not announced for more than
            // active_peer_ttl seconds. User peer count and torrent peer
            // count are updated to reflect.
            if peer.updated_at < active_cutoff && peer.is_active {
                peer.is_active = false;
                all_inactivated_peers.push(peer_update::Index {
                    torrent_id: *torrent_id,
                    peer_id: index.peer_id,
                    user_id: index.user_id,
                });

                arc.users.write().entry(index.user_id).and_modify(|user| {
                    if peer.is_seeder {
                        user.num_seeding = user.num_seeding.saturating_sub(1);
                    } else {
                        user.num_leeching = user.num_leeching.saturating_sub(1);
                    }
                });
                match peer.is_seeder {
                    true => seeder_delta -= 1,
                    false => leecher_delta -= 1,
                }
            }
        }

        // Update peer count of torrents and users
        if seeder_delta != 0 || leecher_delta != 0 {
            torrent.seeders = torrent.seeders.saturating_add_signed(seeder_delta);
            torrent.leechers = torrent.leechers.saturating_add_signed(leecher_delta);

            arc.torrent_updates.lock().upsert(
                torrent_update::Index {
                    torrent_id: torrent_id.to_owned(),
                },
                TorrentUpdate {
                    seeder_delta,
                    leecher_delta,
                    times_completed_delta: 0,
                },
            );
        }
    }

    let removed_count = all_removed_peers.len() as u64;
    remove_peers_from_database(&arc.pool, &all_removed_peers).await;
    mark_peers_inactive_in_database(&arc.pool, &all_inactivated_peers, active_cutoff).await;
    removed_count
}
