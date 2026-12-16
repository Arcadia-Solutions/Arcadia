use arcadia_common::error::{Error, Result};

use super::{Validate, require_not_blank};
use crate::models::{
    torrent_request::{TorrentRequestUnfill, UserCreatedTorrentRequest},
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

impl Validate for UserCreatedTorrentRequest {
    fn validate(&self) -> Result<()> {
        self.initial_vote.validate()
    }
}

impl Validate for TorrentRequestUnfill {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.reason, Error::TorrentRequestUnfillReasonEmpty)
    }
}
