use arcadia_common::error::{Error, Result};

use super::{Validate, require_not_blank};
use crate::models::{
    arcadia_settings::TorrentRequestVoteCurrency,
    torrent_request::{
        EditedTorrentRequest, TorrentRequestMediaAttributes, TorrentRequestUnfill,
        UserCreatedTorrentRequest,
    },
    torrent_request_vote::UserCreatedTorrentRequestVote,
};

impl UserCreatedTorrentRequestVote {
    /// Requires a bounty in at least one of the enabled currencies
    pub fn validate(&self, vote_currencies: &[TorrentRequestVoteCurrency]) -> Result<()> {
        if self.bounty_upload < 0 || self.bounty_bonus_points < 0 {
            return Err(Error::VoteBountyNegative);
        }
        let has_bounty = vote_currencies.iter().any(|currency| match currency {
            TorrentRequestVoteCurrency::Upload => self.bounty_upload > 0,
            TorrentRequestVoteCurrency::BonusPoints => self.bounty_bonus_points > 0,
        });
        if !has_bounty {
            return Err(Error::VoteBountyRequired);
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

impl UserCreatedTorrentRequest {
    pub fn validate(&self, vote_currencies: &[TorrentRequestVoteCurrency]) -> Result<()> {
        self.initial_vote.validate(vote_currencies)?;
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
