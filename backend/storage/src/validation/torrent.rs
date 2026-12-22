use arcadia_common::error::{Error, Result};

use super::Validate;
use crate::models::torrent::{
    EditedTorrent, MediaKind, TorrentMediaAttributes, UploadedTorrent, VideoResolution,
};

/// Longest mediainfo or rip log accepted, both are sent back with every torrent of a title group
/// and a log is parsed while handling the request
pub const MAX_TORRENT_TEXT_LENGTH: usize = 512 * 1024;

fn validate_container_and_texts<'a>(
    container: &str,
    mediainfo: Option<&str>,
    logs: impl Iterator<Item = &'a str>,
) -> Result<()> {
    if container.is_empty() {
        return Err(Error::RequiredFieldMissing("container"));
    }
    let texts = mediainfo
        .map(|mediainfo| ("mediainfo", mediainfo))
        .into_iter()
        .chain(logs.map(|log| ("log", log)));
    for (field, text) in texts {
        // surrounding whitespace is trimmed before the texts are stored
        if text.trim().len() > MAX_TORRENT_TEXT_LENGTH {
            return Err(Error::TorrentTextTooLong(field, MAX_TORRENT_TEXT_LENGTH));
        }
    }
    Ok(())
}

impl Validate for UploadedTorrent {
    fn validate(&self) -> Result<()> {
        validate_container_and_texts(
            &self.container,
            self.mediainfo.as_ref().map(|mediainfo| mediainfo.as_str()),
            self.logs.iter().map(|log| log.as_str()),
        )
    }
}

impl Validate for EditedTorrent {
    fn validate(&self) -> Result<()> {
        validate_container_and_texts(
            &self.container,
            self.mediainfo.as_deref(),
            self.logs.iter().map(String::as_str),
        )
    }
}

/// Requires the same attributes as the torrent form of the frontend, extras only require their
/// languages
pub(crate) fn require_torrent_attributes(
    media_kind: MediaKind,
    media: &TorrentMediaAttributes,
    mediainfo: Option<&str>,
    is_extras: bool,
) -> Result<()> {
    let is_video = media_kind == MediaKind::Video;
    let has_audio = matches!(
        media_kind,
        MediaKind::Video | MediaKind::Music | MediaKind::SpokenAudio
    );
    let is_other_resolution =
        is_video && matches!(media.video_resolution, Some(VideoResolution::Other));
    let is_unset = |size: Option<i32>| matches!(size, None | Some(0));

    let missing_field = if media_kind != MediaKind::Music && media.languages.is_empty() {
        "language"
    } else if is_extras {
        return Ok(());
    } else if is_video && mediainfo.is_none() {
        "mediainfo"
    } else if is_video && media.video_codec.is_none() {
        "video codec"
    } else if is_video && media.video_resolution.is_none() {
        "video resolution"
    } else if is_other_resolution && is_unset(media.video_resolution_other_x) {
        "video resolution width"
    } else if is_other_resolution && is_unset(media.video_resolution_other_y) {
        "video resolution height"
    } else if has_audio && media.audio_codec.is_none() {
        "audio codec"
    } else {
        return Ok(());
    };
    Err(Error::RequiredFieldMissing(missing_field))
}
