use arcadia_common::error::{Error, Result};

use super::{Validate, require_not_blank};
use crate::models::{
    torrent_request::{
        EditedTorrentRequest, TorrentRequestMediaAttributes, TorrentRequestUnfill,
        UserCreatedTorrentRequest,
    },
    torrent_request_vote::UserCreatedTorrentRequestVote,
};

impl Validate for UserCreatedTorrentRequestVote {
    fn validate(&self) -> Result<()> {
        if self.bounty_upload < 0 || self.bounty_bonus_points < 0 {
            return Err(Error::VoteBountyNegative);
        }
        Ok(())
    }
}

impl Validate for TorrentRequestMediaAttributes {
    fn validate(&self) -> Result<()> {
        if self
            .minimum_log_score
            .is_some_and(|score| !(0..=100).contains(&score))
        {
            return Err(Error::MinimumLogScoreOutOfRange);
        }
        Ok(())
    }
}

impl Validate for UserCreatedTorrentRequest {
    fn validate(&self) -> Result<()> {
        self.initial_vote.validate()?;
        self.media.validate()
    }
}

impl Validate for EditedTorrentRequest {
    fn validate(&self) -> Result<()> {
        self.media.validate()
    }
}

impl Validate for TorrentRequestUnfill {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.reason, Error::TorrentRequestUnfillReasonEmpty)
    }
}
