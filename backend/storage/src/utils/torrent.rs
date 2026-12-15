use arcadia_common::error::{Error, Result};
use bip_metainfo::{Info, InfoBuilder, InfoHash, MetainfoBuilder, PieceLength};
use cambia_core::integrity::Integrity;
use std::borrow::Cow;

use crate::models::torrent::LogChecksum;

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

/// A rip log scored with the OPS rules
pub struct ScoredRipLog {
    pub text: String,
    pub score: i32,
    pub checksum: LogChecksum,
    /// reason and points of each deduction
    pub deductions: Vec<String>,
}

/// Scores the rip log sent with a torrent, `None` when it is missing or blank. cambia unwraps
/// some values it expects in a log, so a panic on a malformed one is caught and reported as an
/// unsupported log instead of killing the request.
pub fn score_rip_log(log: Option<&str>) -> Result<Option<ScoredRipLog>> {
    let Some(text) = log.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    check_torrent_text_length("log", Some(text))?;
    // cambia only splits a combined EAC log on a separator line with CRLF line endings, which a
    // browser textarea turns into LF. The EAC checksum ignores line endings, unlike the XLD one.
    let parsed_text = if text.starts_with("Exact Audio Copy") && !text.contains('\r') {
        Cow::Owned(text.replace(
            "\n------------------------------------------------------------\n",
            "\r\n------------------------------------------------------------\r\n",
        ))
    } else {
        Cow::Borrowed(text)
    };
    let response = std::panic::catch_unwind(|| {
        cambia_core::handler::parse_log_bytes(Vec::new(), parsed_text.as_bytes())
    })
    .ok()
    .and_then(|response| response.ok())
    .ok_or(Error::RipLogUnsupported)?;
    let integrities = || {
        response
            .parsed
            .parsed_logs
            .iter()
            .map(|log| &log.checksum.integrity)
    };
    let checksum = if integrities().any(|integrity| *integrity == Integrity::Mismatch) {
        LogChecksum::Invalid
    } else if integrities().any(|integrity| *integrity == Integrity::Unknown) {
        LogChecksum::Missing
    } else {
        LogChecksum::Valid
    };
    let evaluation = response
        .evaluation_combined
        .into_iter()
        .next()
        .ok_or(Error::RipLogUnsupported)?;
    let score = evaluation
        .combined_score
        .parse::<i32>()
        .map_err(|_| Error::RipLogUnsupported)?
        .max(0);
    let deductions = evaluation
        .evaluations
        .iter()
        .flat_map(|log_evaluation| &log_evaluation.evaluation_units)
        .filter(|unit| unit.unit_score != "0")
        .map(|unit| format!("{} (-{} points)", unit.data.message, unit.unit_score))
        .collect();
    Ok(Some(ScoredRipLog {
        text: text.to_owned(),
        score,
        checksum,
        deductions,
    }))
}
