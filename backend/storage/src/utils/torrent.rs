use arcadia_common::error::{Error, Result};
use bip_metainfo::{Info, InfoBuilder, InfoHash, MetainfoBuilder, PieceLength};
use cambia_core::integrity::Integrity;

use crate::models::torrent::{LogChecksum, LogDeduction};

/// Sets the info-dictionary fields that determine a torrent's info hash: the
/// `private` flag is forced on, the original piece length is preserved and the
/// configured source tag is injected. Implemented for both builders so that the
/// hash computed on upload/rehash always matches the .torrent served on download.
pub trait NormalizedInfoFields<'a>: Sized {
    fn with_normalized_info_fields(self, info: &Info, torrent_source_tag: Option<&'a str>) -> Self;
}

macro_rules! impl_normalized_info_fields {
    ($builder:ident) => {
        impl<'a> NormalizedInfoFields<'a> for $builder<'a> {
            fn with_normalized_info_fields(
                self,
                info: &Info,
                torrent_source_tag: Option<&'a str>,
            ) -> Self {
                self.set_private_flag(Some(true))
                    .set_piece_length(PieceLength::Custom(info.piece_length() as usize))
                    .set_source(torrent_source_tag)
            }
        }
    };
}

impl_normalized_info_fields!(InfoBuilder);
impl_normalized_info_fields!(MetainfoBuilder);

/// Computes the info hash of a torrent the way it is served on download:
/// the `private` flag is forced on and the configured source tag is injected
/// into the info dictionary.
pub fn compute_torrent_info_hash(
    info: &Info,
    torrent_source_tag: Option<&str>,
) -> Result<InfoHash> {
    let info_normalized = InfoBuilder::new()
        .with_normalized_info_fields(info, torrent_source_tag)
        .build(1, info, |_| {})
        .map_err(|_| Error::TorrentFileInvalid)?;

    Ok(InfoHash::from_bytes(&info_normalized))
}

/// Longest mediainfo or rip log accepted, both are sent back with every torrent of a title group
/// and a log is parsed while handling the request
pub const MAX_TORRENT_TEXT_LENGTH: usize = 512 * 1024;

pub fn check_torrent_text_length(field: &'static str, text: Option<&str>) -> Result<()> {
    if text.is_some_and(|text| text.len() > MAX_TORRENT_TEXT_LENGTH) {
        return Err(Error::TorrentTextTooLong(field, MAX_TORRENT_TEXT_LENGTH));
    }
    Ok(())
}

/// The rip logs of a torrent scored with the OPS rules, one log per disc
pub struct ScoredRipLogs {
    pub texts: Vec<String>,
    /// lowest score of the logs
    pub score: i32,
    pub checksum: LogChecksum,
    /// reasons are prefixed with the log number when there are several logs
    pub deductions: Vec<LogDeduction>,
}

/// Scores the rip logs sent with a torrent, each one on its own, `None` when they are all blank
pub fn score_rip_logs<'a>(
    logs: impl IntoIterator<Item = &'a str>,
) -> Result<Option<ScoredRipLogs>> {
    let texts: Vec<String> = logs
        .into_iter()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .collect();
    if texts.is_empty() {
        return Ok(None);
    }
    let mut score = 100;
    let mut checksum = LogChecksum::Valid;
    let mut deductions = Vec::new();
    for (index, text) in texts.iter().enumerate() {
        check_torrent_text_length("log", Some(text))?;
        // cambia panics on some malformed logs (e.g. reversed slice bounds in the XLD parser)
        let response = std::panic::catch_unwind(|| {
            cambia_core::handler::parse_log_bytes(Vec::new(), text.as_bytes())
        })
        .ok()
        .and_then(|response| response.ok())
        .ok_or(Error::RipLogUnsupported)?;
        // an 'invalid' checksum of any log wins over a 'missing' one
        for log in &response.parsed.parsed_logs {
            match log.checksum.integrity {
                Integrity::Mismatch => checksum = LogChecksum::Invalid,
                Integrity::Unknown if checksum == LogChecksum::Valid => {
                    checksum = LogChecksum::Missing
                }
                _ => {}
            }
        }
        let evaluation = response
            .evaluation_combined
            .into_iter()
            .next()
            .ok_or(Error::RipLogUnsupported)?;
        let log_score = evaluation
            .combined_score
            .parse::<i32>()
            .map_err(|_| Error::RipLogUnsupported)?;
        score = score.min(log_score.max(0));
        let prefix = if texts.len() > 1 {
            format!("Log {}: ", index + 1)
        } else {
            String::new()
        };
        deductions.extend(
            evaluation
                .evaluations
                .iter()
                .flat_map(|log_evaluation| &log_evaluation.evaluation_units)
                .map(|unit| LogDeduction {
                    reason: format!("{prefix}{}", unit.data.message),
                    points: unit.unit_score.parse().unwrap_or_default(),
                })
                .filter(|deduction| deduction.points != 0),
        );
    }
    Ok(Some(ScoredRipLogs {
        texts,
        score,
        checksum,
        deductions,
    }))
}
